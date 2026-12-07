# Threat model — `laravel-rust-htmldiff`

`laravel-rust-htmldiff` processes potentially untrusted HTML revisions (for example wiki page histories) and caller-configured block grouping patterns to produce visual HTML diffs.

## Assets and trust boundaries

- **Untrusted inputs:** `old_html` and `new_html` strings supplied by wiki editors or external documents; optional `block_expressions` strings when exposed via configuration.
- **Process resources:** CPU time, heap memory, and call stack depth inside the host application.
- **Downstream rendering boundary:** Callers embedding the returned HTML in a web response.

## Threats and mitigations

### T1 — Untrusted HTML / script passthrough (XSS)
- **Risk:** `Diff::execute` / `Diff::build` preserves input HTML tags, attributes, and entities verbatim outside `<ins>`/`<del>` wrappers (and preserves lowercase `<img`-prefixed tokens inside `<ins>`/`<del>`). Rendering diff output from untrusted inputs without sanitization allows active HTML/script execution.
- **Mitigation:**
  - Clearly document in `design/SPEC.md`, `README.md`, `docs/security.md`, and rustdoc that `laravel-rust-htmldiff` is a diff generator and **not** an HTML sanitizer; callers must sanitize untrusted diff output with an allow-list sanitizer such as `laravel-rust-purifier` (the same defense-in-depth pattern BookStack uses in `PageRevisionController`).
  - Diff wrapper tags emitted by this crate use only fixed literal tag names (`ins`, `del`) and fixed literal CSS classes (`diffins`, `diffdel`, `diffmod`, `mod`), never interpolating user input into attributes or tag names.

### T2 — Expensive regex compilation or block-expression scanning via `add_block_expression`
- **Risk:** PHP's `preg_match_all` uses backtracking PCRE, where crafted or misconfigured block expressions can cause exponential runtime or excessive memory allocation. Even with a finite-automaton regex engine, oversized raw pattern strings can allocate unbounded memory before compilation, and repeated `Regex::find_iter` scanning across a long input has worst-case `O(m * n^2)` complexity in `regex` when a pattern frequently fails near the end of the remaining input.
- **Mitigation:**
  - Reject oversized raw pattern strings before copying or parsing via `Limits::max_block_expression_bytes` (default 4 KiB), returning `HtmlDiffError::BlockExpressionTooLong` without cloning the oversized pattern string.
  - Cap the number of block expressions (`Limits::max_block_expressions`, default `64`).
  - Compile every block expression through Rust's finite-automaton `regex` crate with both `RegexBuilder::size_limit(limits.regex_size_limit)` and `RegexBuilder::dfa_size_limit(limits.regex_dfa_size_limit)` (default 1 MiB each). No unchecked pre-compiled regex bypass exists.
  - Reject unsupported PCRE constructs (backreferences, lookarounds) and unknown flags cleanly via `HtmlDiffError::InvalidBlockExpression`.
  - Ignore zero-width block matches so a crafted pattern cannot trap the tokenizer in grouping mode through end of input.
  - Document honestly in `docs/security.md` that `find_iter` runs before the matcher comparison counter and can exhibit quadratic behavior in input length on adversarial patterns; applications should treat block expressions as trusted configuration or enforce tight `max_input_bytes` when accepting user-supplied patterns.

### T3 — Stack overflow, memory exhaustion, or quadratic tokenization/matching blowup on adversarial HTML
- **Risk:** Deeply alternating documents could overflow the call stack in recursive `findMatchingBlocks`; repeated `&nbsp;` joins could trigger quadratic token rescanning; huge inputs or repetitive token streams under default `repeating_words_accuracy = 1.0` could exhaust memory or trigger billions of candidate occurrence comparisons in `MatchFinder`.
- **Mitigation:**
  - Replace PHP's recursive `findMatchingBlocks` with an explicit heap-allocated work stack (zero recursion, bounded by token count).
  - Track whitespace token classification in `O(1)` during tokenization so repeated `&nbsp;` joins never rescan the accumulated whitespace token (keeping default block-free tokenization linear in input bytes).
  - Enforce `Limits` before and during tokenization (`max_input_bytes` default 4 MiB per side, `max_tokens` default 500,000 per side), returning typed `HtmlDiffError::InputTooLarge` / `TooManyTokens`.
  - Enforce a deterministic candidate-comparison budget (`Limits::max_match_comparisons`, default `10_000_000`) counted on every inner candidate occurrence check across all `MatchFinder` passes, returning `HtmlDiffError::WorkBudgetExceeded` cleanly. Note: this counter bounds candidate comparisons in `MatchFinder::find_match` (not wall-clock time, regex scanning, or window-index construction, which are bounded separately by `max_input_bytes`, `max_tokens`, and pattern limits).

### T4 — Non-finite or out-of-range numeric options
- **Risk:** `NaN`, `Infinity`, or negative `repeating_words_accuracy` / `orphan_match_threshold` could produce unexpected threshold comparisons or bypass orphan/repeating-word bounds.
- **Mitigation:**
  - Validate up front that `repeating_words_accuracy` and `orphan_match_threshold` are finite floats within `0.0..=1.0`, returning `HtmlDiffError::InvalidOption` otherwise (before any equality shortcut or matching work).

### T5 — Panics, UTF-8 boundary slicing errors, or memory unsafety
- **Risk:** Malformed HTML fragments, unclosed tags/entities, multibyte UTF-8 sequences, or overlapping block expressions could cause panics or out-of-bounds slicing.
- **Mitigation:**
  - Workspace enforces `#![forbid(unsafe_code)]`, `clippy::unwrap_used = "deny"`, and `clippy::expect_used = "deny"`.
  - Tokenization operates strictly on Rust `&str` / `char_indices()` with exact UTF-8 byte spans (never slicing mid-UTF-8 codepoint).
  - Fuzz targets in `fuzz/` (`diff_html`, `split_words`, `block_expressions`) exercise `Diff`, `WordSplitter`, and `add_block_expression` on arbitrary byte inputs under tight limits.
