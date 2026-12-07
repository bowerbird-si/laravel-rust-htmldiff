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
  - Clearly document in `design/SPEC.md`, `README.md`, `docs/`, and rustdoc that `laravel-rust-htmldiff` is a diff generator and **not** an HTML sanitizer; callers must sanitize untrusted diff output with an allow-list sanitizer such as `laravel-rust-purifier` (the same defense-in-depth pattern BookStack uses in `PageRevisionController`).
  - Diff wrapper tags emitted by this crate use only fixed literal tag names (`ins`, `del`) and fixed literal CSS classes (`diffins`, `diffdel`, `diffmod`, `mod`), never interpolating user input into attributes or tag names.

### T2 — Catastrophic regex backtracking via `add_block_expression`
- **Risk:** PHP's `preg_match_all` uses backtracking PCRE, where crafted or misconfigured block expressions can cause exponential runtime or excessive DFA memory growth on adversarial HTML.
- **Mitigation:**
  - Compile every block expression through Rust's linear-time `regex` crate with both `RegexBuilder::size_limit(limits.regex_size_limit)` and `RegexBuilder::dfa_size_limit(limits.regex_dfa_size_limit)` (default 1 MiB each). No unchecked pre-compiled regex bypass exists.
  - Cap the number of block expressions (`Limits::max_block_expressions`, default `64`).
  - Reject unsupported PCRE constructs (backreferences, lookarounds) and unknown flags cleanly via `HtmlDiffError::InvalidBlockExpression`.
  - Ignore zero-width block matches so a crafted pattern cannot trap the tokenizer in grouping mode through end of input.

### T3 — Stack overflow, memory exhaustion, or quadratic CPU blowup on adversarial HTML
- **Risk:** Deeply alternating documents could overflow the call stack in recursive `findMatchingBlocks`; huge inputs (multi-megabyte embedded images or hundreds of thousands of repetitive tokens under default `repeating_words_accuracy = 1.0`) could exhaust memory or trigger billions of inner-loop candidate comparisons in `MatchFinder`.
- **Mitigation:**
  - Replace PHP's recursive `findMatchingBlocks` with an explicit heap-allocated work stack (zero recursion, bounded by token count).
  - Enforce `Limits` before and during tokenization (`max_input_bytes` default 4 MiB per side, `max_tokens` default 500,000 per side), returning typed `HtmlDiffError::InputTooLarge` / `TooManyTokens`.
  - Enforce a deterministic matching work budget (`Limits::max_match_comparisons`, default `10_000_000`) counted on every candidate occurrence check across all `MatchFinder` passes, returning `HtmlDiffError::WorkBudgetExceeded` cleanly before request latency can become unbounded.

### T4 — Non-finite or out-of-range numeric options
- **Risk:** `NaN`, `Infinity`, or negative `repeating_words_accuracy` / `orphan_match_threshold` could produce unexpected threshold comparisons or bypass orphan/repeating-word bounds.
- **Mitigation:**
  - Validate up front that `repeating_words_accuracy` and `orphan_match_threshold` are finite floats within `0.0..=1.0`, returning `HtmlDiffError::InvalidOption` otherwise (before any equality shortcut or matching work).

### T5 — Panics, UTF-8 boundary slicing errors, or memory unsafety
- **Risk:** Malformed HTML fragments, unclosed tags/entities, multibyte UTF-8 sequences, or overlapping block expressions could cause panics or out-of-bounds slicing.
- **Mitigation:**
  - Workspace enforces `#![forbid(unsafe_code)]`, `clippy::unwrap_used = "deny"`, and `clippy::expect_used = "deny"`.
  - Tokenization operates strictly on Rust `&str` / `char_indices()` with exact UTF-8 byte spans (never slicing mid-UTF-8 codepoint).
  - Fuzz targets in `fuzz/` exercise `Diff::execute`, `WordSplitter::convert_html_to_list_of_words`, and `add_block_expression` on arbitrary UTF-8 inputs under tight limits.
