# `laravel-rust-htmldiff` specification

`laravel-rust-htmldiff` is a Rust port of [`ssddanbrown/htmldiff`](https://codeberg.org/danb/HtmlDiff) `v2.0.0` (commit `b7bc848b01ae6e26a3e4ad4f07cd816e6faa8fe8`, MIT License), generating visual HTML diffs marked up with `<ins>` and `<del>` tags for Laravel for Rust.

## Crate architecture

| Crate | Purpose | Framework dependency |
| --- | --- | --- |
| `laravel-rust-htmldiff-core` (`crates/core`) | Framework-free HTML word splitter, longest-match block finder, orphan filter, and diff HTML renderer | None (`regex`, `thiserror`) |
| `laravel-rust-htmldiff` (`crates/laravel-rust-htmldiff`) | Re-exports `laravel-rust-htmldiff-core` and provides `HtmlDiffConfig`, `HtmlDiff`, and `HtmlDiffServiceProvider` for Laravel for Rust | `laravel-rust` 0.2 (`default-features = false`) |

Both crates enforce `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, `clippy::unwrap_used = "deny"`, and `clippy::expect_used = "deny"` on Rust edition 2024 and MSRV 1.99.

Upstream internal classes (`Action`, `Mode`, `DiffMatch`, `Operation`, `MatchOptions`, `MatchFinder`, `Utils`) are kept `pub(crate)` in `laravel-rust-htmldiff-core`; only `Diff`, `WordSplitter`, `Limits`, and `HtmlDiffError` form the public core API.

## Public API

### `laravel-rust-htmldiff-core`

- **`Diff::execute(old_html: &str, new_html: &str) -> Result<String, HtmlDiffError>`**
  Convenience entry point equivalent to PHP's `Diff::excecute($old, $new)` using default options and default `Limits`. Delegates directly to `Diff::new(old_html, new_html).build()`.
- **`Diff<'a>`** reusable builder (`Clone`, `Debug`):
  - `Diff::new(old_html: &'a str, new_html: &'a str) -> Self`
  - `repeating_words_accuracy(&mut self, value: f64) -> &mut Self` — default `1.0`. Must be finite and in `0.0..=1.0`.
  - `ignore_whitespace_differences(&mut self, ignore: bool) -> &mut Self` — default `true`.
  - `orphan_match_threshold(&mut self, value: f64) -> &mut Self` — default `0.0`. Must be finite and in `0.0..=1.0`.
  - `add_block_expression(&mut self, expression: impl Into<Cow<'a, str>>) -> &mut Self` — appends a borrowed or owned pattern string used to group matched spans into a single diff token without copying borrowed patterns before limit validation.
  - `limits(&mut self, limits: Limits) -> &mut Self` — overrides default resource and work limits.
  - `build(&self) -> Result<String, HtmlDiffError>` — borrows `&self` without mutating or clearing inputs (repeatable builds return identical output).
- **`WordSplitter`**
  - `WordSplitter::convert_html_to_list_of_words(text: &str, block_expressions: &[&str]) -> Result<Vec<String>, HtmlDiffError>` — splits HTML into the exact token stream used by `Diff`, using default `Limits`.
  - `WordSplitter::convert_html_to_list_of_words_with_limits(text: &str, block_expressions: &[&str], limits: &Limits) -> Result<Vec<String>, HtmlDiffError>`
- **`Limits`** (`#[non_exhaustive]`, `Clone`, `Debug`, `PartialEq`, `Eq`):
  - `max_input_bytes: usize` — default `4 * 1024 * 1024` (4 MiB per input string).
  - `max_tokens: usize` — default `500_000` (per input string).
  - `max_block_expressions: usize` — default `64`.
  - `max_block_expression_bytes: usize` — default `4 * 1024` (4 KiB raw source length per block expression, checked before parsing or allocation).
  - `regex_size_limit: usize` — default `1 * 1024 * 1024` (1 MiB compiled regex limit via `RegexBuilder::size_limit`).
  - `regex_dfa_size_limit: usize` — default `1 * 1024 * 1024` (1 MiB DFA cache limit via `RegexBuilder::dfa_size_limit`).
  - `max_match_comparisons: usize` — default `10_000_000` (total candidate occurrence checks across all `MatchFinder` passes in a single `build()` call; does not meter regex scanning or window-index construction).
  - Constructors & fluent setters: `Limits::default()`, `Limits::new()`, `Limits::unlimited()`, `with_max_input_bytes`, `with_max_tokens`, `with_max_block_expressions`, `with_max_block_expression_bytes`, `with_regex_size_limit`, `with_regex_dfa_size_limit`, `with_max_match_comparisons`, plus public getter methods for each field.
- **`HtmlDiffError`** (`#[non_exhaustive]`, `thiserror::Error`, `Clone`, `Debug`, `PartialEq`, `Eq`):
  - `InvalidOption { name: &'static str, message: &'static str }`
  - `BlockExpressionTooLong { actual: usize, max: usize }`
  - `InvalidBlockExpression { expression: String, message: String }`
  - `OverlappingBlockExpression { expression: String, offset: usize }`
  - `InputTooLarge { side: &'static str, actual: usize, max: usize }`
  - `TooManyTokens { side: &'static str, actual: usize, max: usize }`
  - `TooManyBlockExpressions { actual: usize, max: usize }`
  - `WorkBudgetExceeded { max: usize }`

### `laravel-rust-htmldiff` (`laravel` module)

- **`HtmlDiffConfig`** (`#[non_exhaustive]`, `Clone`, `Debug`, `Default`, `PartialEq`):
  - Constructed via `HtmlDiffConfig::default()` or `HtmlDiffConfig::new()`.
  - Public fluent setters: `with_repeating_words_accuracy`, `with_ignore_whitespace_differences`, `with_orphan_match_threshold`, `with_block_expression`, `with_block_expressions`, `with_limits`, plus public getter methods for every field.
  - `HtmlDiffConfig::diff(&self, old_html: &str, new_html: &str) -> Result<String, HtmlDiffError>` builds a configured `Diff` and returns `build()`.
- **`HtmlDiff`** (`Clone`, `Debug`):
  - Service wrapper constructed from `HtmlDiffConfig` (`HtmlDiff::new(config)` / `HtmlDiff::config(&self) -> &HtmlDiffConfig` / `HtmlDiff::diff(&self, old_html: &str, new_html: &str) -> Result<String, HtmlDiffError>`).
- **`HtmlDiffServiceProvider`**:
  - Implements `laravel::foundation::ServiceProvider`.
  - Seeds default `HtmlDiffConfig` in `config()` if absent and registers an application-scoped `HtmlDiff` singleton in `register()` reading the registered `HtmlDiffConfig`.

## Validation order and builder lifecycle

Both `Diff::execute` and `Diff::build(&self)` execute in this deterministic order:

1. Validate `repeating_words_accuracy` and `orphan_match_threshold` are finite and in `0.0..=1.0` (`InvalidOption`).
2. Validate `block_expressions.len() <= limits.max_block_expressions` (`TooManyBlockExpressions`) and compile every block expression with both `regex_size_limit` and `regex_dfa_size_limit` (`InvalidBlockExpression`).
3. Validate `old_html.len() <= limits.max_input_bytes` (`side: "old"`) and `new_html.len() <= limits.max_input_bytes` (`side: "new"`) (`InputTooLarge`).
4. If `old_html == new_html`, return `Ok(new_html.to_owned())` immediately.
5. Tokenize `old_html` then `new_html` (enforcing `max_tokens` per side and rejecting duplicate block start offsets with `OverlappingBlockExpression`).
6. Run iterative matching-block decomposition (charging every candidate position check in `MatchFinder` against `max_match_comparisons`, returning `WorkBudgetExceeded` if exceeded), remove orphans, and render diff HTML.

Unlike PHP's single-use `build()` (which clears `$oldText` and `$newText` after an unequal build and does not validate options or patterns before the equality shortcut), Rust keeps `Diff::build(&self)` repeatable and validates options, patterns, and limits up front.

## Block expression syntax

Each string passed to `add_block_expression` is parsed as follows:

1. **PHP slash-delimited syntax:** If the expression begins with `'/'` and contains a later unescaped `'/'` (where `'/'` is escaped by an odd number of preceding backslashes) followed exclusively by zero or more ASCII alphabetic characters (`[a-zA-Z]*`), it is treated as `/body/flags`:
   - Every `\/` in `body` is unescaped to `/`.
   - Supported flags are `i` (case-insensitive), `m` (multi-line), `s` (dot matches newline), `u` (Unicode), and `x` (ignore whitespace). Any other flag returns `HtmlDiffError::InvalidBlockExpression`.
   - Note: PHP's `/pattern/` without `u` uses ASCII classes for `\d`, `\s`, `\w`, whereas Rust's `regex` defaults to Unicode classes on UTF-8 strings unless `(?-u)` is used. Callers requiring strict ASCII shorthand matching may use `[0-9]` / `[ \t\n\r\f]`.
2. **Raw Rust regex syntax:** Any string that does not match `/body/flags` is compiled directly as a Rust `regex` pattern.
3. Every compiled regex sets `RegexBuilder::size_limit(limits.regex_size_limit)` and `RegexBuilder::dfa_size_limit(limits.regex_dfa_size_limit)`. Unsupported PCRE constructs (lookarounds, backreferences) fail with `HtmlDiffError::InvalidBlockExpression`.

## Exact behavioral contract (PHP `v2.0.0` parity)

### 1. Tokenization (`WordSplitter`)

- Four state-machine modes: `Character` (initial), `Tag`, `Whitespace`, `Entity`.
- Iterates `text.char_indices()` so every character is a complete UTF-8 scalar at its start byte offset `byte_idx`.
- **Block grouping:**
  - Before scanning, runs each compiled block expression via `find_iter(text)`.
  - Zero-width matches (`m.start() == m.end()`) are ignored (preventing PHP's infinite-grouping behavior when a zero-width match fires).
  - Duplicate start byte offsets (`block_locations.contains_key(&m.start())`) return `HtmlDiffError::OverlappingBlockExpression { expression, offset: m.start() }`.
  - Stores `block_locations[m.start()] = m.end()` (exact UTF-8 byte end).
  - During the character loop, maintain `last_char_bytes: usize` (initialized to `1`, matching PHP's `$lastCharSize = 1`). When `block_locations` is non-empty:
    1. First check exit: if `is_grouping && grouping_until.is_some_and(|end| byte_idx >= end)`, set `is_grouping = false` and `grouping_until = None`.
    2. Then check entry: if `let Some(&end) = block_locations.get(&byte_idx)`, set `is_grouping = true` and `grouping_until = Some(end)` (a later start inside an active span replaces `grouping_until`, even if shorter, matching PHP).
    3. If `is_grouping`, append `ch` directly to `current_word` (without flushing `current_word` and without updating `last_char_bytes`), set `mode = Character`, and `continue`.
  - **Expected block tokenization examples:**
    - Date grouping (`'This is a date 1 Jan 2016 that'`, expression `'/[\d]{1,2}[\s]*(Jan|Feb)[\s]*[\d]{4}/'`):
      `["This", " ", "is", " ", "a", " ", "date", " 1 Jan 2016", " ", "that"]` (preceding `" "` was still in `current_word` on group entry, matching `HtmlDiffTest.php:111`).
    - Nested shortening span (`"abcdefghij"`, expr 1 matching `"abcdefghij"` `[0..10]`, expr 2 matching `"def"` `[3..6]`):
      `grouping_until` becomes `10` at `0`, replaced by `6` at `3`, exits at `6`. When `'g'` arrives at byte `6`, `Character` mode checks the trailing `last_char_bytes` (`1`) bytes of `"abcdef"` (`"f"`), sees a word character, and appends `'g'` through `'j'`, yielding `["abcdefghij"]`. For `"ab def gh"` with `[0..9]` and `[3..6]`, exiting at `6` meets `' '` -> `Whitespace`, yielding `["ab def", " ", "gh"]`.
    - Zero-width match (`"a b"`, expression `'^'`): ignored, producing `["a", " ", "b"]`.
    - Match starting on multibyte UTF-8 (`"a été b"`, expression `'été'`):
      `["a", " été", " ", "b"]` (checked at the start byte of `'é'` with exact UTF-8 byte end, never splitting UTF-8 codepoints).
- **State transitions:**
  - `Character`:
    - `'<'`: flush non-empty `current_word`, start `"<"`, `last_char_bytes = 1`, `mode = Tag`.
    - `'&'`: flush non-empty `current_word`, start `"&"`, `last_char_bytes = 1`, `mode = Entity`.
    - ASCII whitespace (`is_ascii_ws(ch)`): flush non-empty `current_word`, start `ch`, `last_char_bytes = ch.len_utf8()`, `mode = Whitespace`.
    - If `(is_word_char(ch) && current_word.is_empty()) || trailing_suffix_is_word(&current_word, last_char_bytes)` (matching PHP's exact `&&` / `||` precedence and `substr($currentWord, -$lastCharSize)` check in `WordSplitter.php:97-98`, where `trailing_suffix_is_word` slices `&bytes[start..]` with `start = if last_char_bytes == 0 || last_char_bytes >= bytes.len() { 0 } else { bytes.len() - last_char_bytes }` and returns `std::str::from_utf8(&bytes[start..]).is_ok_and(is_word)`, so `last_char_bytes == 0` tests the whole `current_word` and a suffix starting inside a multibyte character returns `false` — yielding `["aé", "x"]` in Rust when `aé` is grouped in `aéx`, whereas PHP's last-byte block lookup yields `["aéx"]`, recorded in `options.json`): append `ch` to `current_word` and update `last_char_bytes = ch.len_utf8()`. Thus a single punctuation character immediately following a word character attaches to that word (`"Voix,"`, `"World!"`).
    - Otherwise: flush non-empty `current_word`, start `ch`, `last_char_bytes = ch.len_utf8()`.
  - `Tag`:
    - `'>'` (first `'>'` encountered, even inside quotes): append `'>'`, push `current_word`, clear `current_word`, `last_char_bytes = 0`, `mode = Character` (`'>'` is never whitespace).
    - Otherwise: append `ch`, `last_char_bytes = ch.len_utf8()`.
  - `Whitespace`:
    - `'<'`: flush, start `"<"`, `last_char_bytes = 1`, `mode = Tag`.
    - `'&'`: flush, start `"&"`, `last_char_bytes = 1`, `mode = Entity`.
    - ASCII whitespace: append `ch`, `last_char_bytes = ch.len_utf8()`.
    - Otherwise: flush, start `ch`, `last_char_bytes = ch.len_utf8()`, `mode = Character`.
  - `Entity`:
    - `'<'`: flush, start `"<"`, `last_char_bytes = 1`, `mode = Tag`.
    - ASCII whitespace: flush, start `ch`, `last_char_bytes = ch.len_utf8()`, `mode = Whitespace`.
    - `';'`: append `';'` if `current_word` non-empty, `last_char_bytes = 1`, push `current_word`. If `words.len() > 2` (strict `> 2`) and both `is_whitespace(&words[len - 2])` and `is_whitespace(&words[len - 1])`: pop both, concatenate them into `current_word`, and switch to `mode = Whitespace`; else clear `current_word`, `last_char_bytes = 0`, and switch to `mode = Character`.
    - `is_word_char(ch)`: append `ch`, `last_char_bytes = ch.len_utf8()`.
    - Otherwise (including a second `'&'`): flush, start `ch`, `last_char_bytes = ch.len_utf8()`, `mode = Character`.
  - End of input: flush non-empty `current_word` (including unfinished tags or entities).
  - **Boundary token expectations:**
    - `"&x<b>"` -> `["&x", "<b>"]`
    - `"&x y"` -> `["&x", " ", "y"]`
    - `"&&amp;"` -> `["&", "&", "amp;"]`
    - `" &nbsp;"` -> `[" ", "&nbsp;"]` (`words.len() == 2`, NOT `> 2`, so not joined)
    - `"x &nbsp;"` -> `["x", " &nbsp;"]` (`words.len() == 3 > 2`, joined into single whitespace token)
- **Character classes:**
  - `is_whitespace(s)`: non-empty concatenation of ASCII whitespace (`' '`, `'\t'`, `'\n'`, `'\r'`, `'\x0b'`, `'\x0c'`) and literal `"&nbsp;"` (matching PHP `/^(\s|&nbsp;)+$/`). During tokenization, whitespace classification of each emitted token is tracked in `O(1)` so repeated `&nbsp;` joins never rescan the growing token.
  - `is_word_char(ch)` / `is_word(s)`: uses `[\p{L}\p{N}\p{Mn}\p{Pc}#@]` (Unicode letters, numbers, nonspacing marks `Mn`, connector punctuation `Pc`, `'#'`, and `'@'`; excluding `Join_Control` U+200C/U+200D, `Mc`, and `Me` to match PCRE2 `/u` `\w` category rules). Because Rust's `regex-syntax` ships Unicode 16 tables while the pinned PHP 8.4 oracle ships PCRE2 10.44 (Unicode 15.1), code points newly assigned in Unicode 16 (such as `U+1C89` and `U+0897`) classify as word characters in Rust and non-word characters in the oracle; this Unicode database version difference is declared in `parity.toml` and covered by conformance cases.

### 2. Tag classification & attribute stripping (`Utils`)

- `is_tag(item)`:
  - If `item.starts_with("<img")` (exact lowercase prefix, so `<img src="x">` and `<imgx>` both return `false`, while `<IMG src="x">` is NOT excluded): return `false`.
  - Otherwise return `true` iff `item` matches `/^\s*<[^>]+>\s*$/` (covers both opening and closing tags; ASCII whitespace only).
- `strip_tag_attributes(word)`:
  - Find first substring matching `<[^\s>]+` (ASCII `\s`, preserving case and closing `'/'`, e.g. `</P>`, `<p`, `<br`). If no match exists (for example `"< >"` or `"< />"`), `tag` falls back to `""` (matching PHP `$matches[0] ?? ''`).
  - If `word.ends_with("/>")` and `!tag.ends_with('/')`, return `tag + "/>"`; otherwise return `tag + ">"`.
  - Examples: `"<p class=\"x\">"` -> `"<p>"`, `"</P>"` -> `"</P>"`, `"<br />"` -> `"<br/>"`, `"<br/>"` -> `"<br/>"`, `"< >"` -> `">"`, `"< />"` -> `"/>"`, `"<img src=\"a\">"` -> unchanged (`is_tag == false`, so attribute changes on `<img` are diffed), `"<IMG src=\"a\">"` -> `"<IMG>"`.

### 3. Match finding & iterative decomposition (`MatchFinder`)

- `match_granularity = 4.min(old_words.len().min(new_words.len()))`.
- `find_match` iterates `g` from `match_granularity` down to `1` and returns on the **first** granularity that yields a non-empty match.
- For granularity `g`:
  - Builds `word_indices: HashMap<String, Vec<usize>>` over sliding `g`-word windows of `new_words[start_new..end_new]`, where each token is normalized by `strip_any_attributes` and (if `ignore_whitespace_differences && is_whitespace`) replaced with `" "`, and the key is the concatenation of the `g` normalized tokens indexed by window end position `i`.
  - Prunes any key whose occurrence count strictly exceeds `(new_words.len() as f64) * repeating_words_accuracy` (using the full `new_words.len()`, not the sub-slice length).
  - Slides a `g`-word window over `old_words[start_old..end_old]`, extending contiguous runs of window matches (`new_len = prev_len_at(pos - 1) + 1`), incrementing the work-budget counter on every candidate occurrence visited.
  - Updates `best` strictly on `new_len > best_size` (earliest match wins ties). A run of `k` matching `g`-word windows spans `size = k + g - 1` tokens starting at `index_in_old - k + 1 - g + 1` and `index_in_new - k + 1 - g + 1`.
- Block decomposition mirrors PHP's in-order recursion (`left`, `match`, `right`) using an explicit heap stack so deep alternations never overflow the call stack while producing identical match order.

### 4. Orphan filtering (`remove_orphans`)

- Appends sentinel match `(old_words.len(), new_words.len(), 0)`.
- Initializes `prev = DiffMatch(0, 0, 0)` and `curr = matches[0]`.
- For each `next` in `&matches[1..]`:
  - Emit `curr` unconditionally if `(prev.end_old == curr.start_old && prev.end_new == curr.start_new) || (curr.end_old == next.start_old && curr.end_new == next.start_new)`.
  - Otherwise compute Unicode scalar counts (`chars().count()`, matching `mb_strlen`) for `old_words[prev.end_old..next.start_old]`, `new_words[prev.end_new..next.start_new]`, and `new_words[curr.start_new..curr.end_new]`, emitting `curr` iff `(curr_len as f64) > (old_dist.max(new_dist) as f64) * orphan_match_threshold`.
  - Unconditionally advance `prev = curr; curr = next;` (even when `curr` was discarded, matching `Diff.php:409`).
- Always emit the final `curr` (sentinel).

### 5. Diff rendering (`insert_tag` & `extract_consecutive_words`)

- `Equal`: emits `new_words[start_new..end_new]` verbatim (bypasses `extract_consecutive_words`).
- `Delete`: `insert_tag("del", "diffdel", old_slice)`.
- `Insert`: `insert_tag("ins", "diffins", new_slice)`.
- `Replace`: `insert_tag("del", "diffmod", old_slice)` followed by `insert_tag("ins", "diffmod", new_slice)`.
- `extract_consecutive_words(words, condition)`:
  - Scans `i = 0..words.len()`: captures `original = words[i]`; ONLY when `i == 0 && words[0] == " "` (exact single ASCII space — not `"  "`, `"\t"`, or `" 1 Jan 2016"`), replaces `words[0]` in-place with `"&nbsp;"`; tests `condition(original)`. Stops at the first token failing `condition` and drains `0..stop`.
- `insert_tag` loop (`while !words.is_empty()`):
  1. Extract `non_tags = extract_consecutive_words(&mut words, |w| !is_tag(w))`.
  2. If `!non_tags.is_empty()`, append `<{tag} class="{css_class}">{non_tags}</{tag}>` (special-case formatting-tag inspection is skipped on this iteration).
  3. Else inspect `words[0]`:
     - If `words[0]` matches ASCII case-insensitive `<(strong|b|i|em|big|small|u|sub|sup|strike|s)[>\t\n\x0b\x0c\r ]+` (ASCII case folding and ASCII whitespace only, matching PHP `Diff.php:53` without `/u`, so `<b\u{00A0}x>` does not trigger injection): push `words[0]` verbatim onto `special_tag_diff_stack`, set `injection = "<ins class=\"mod\">"` (`before = false`), and if `tag == "del"`, drop `words[0]` and all immediately following opening formatting tags.
     - Else if `words[0].to_ascii_lowercase()` is in the 11 closing formatting tags (`</strong>`, `</em>`, `</b>`, `</i>`, `</big>`, `</small>`, `</u>`, `</sub>`, `</sup>`, `</strike>`, `</s>`): pop `opening_tag` from `special_tag_diff_stack`. Compare `opening_tag == words.last().replace('/', "")` (exact case/attributes on `opening_tag`, all `'/'` removed from the final token of the remaining operation slice). Only when equal, set `injection = "</ins>"` (`before = true`). If `tag == "del"`, drop `words[0]` and all immediately following closing formatting tags.
  4. If `words.is_empty() && injection.is_empty()`, break.
  5. Drain `tags = extract_consecutive_words(&mut words, is_tag)` and emit `injection + tags` if `before` else `tags + injection`.

## Out of scope

- **HTML sanitization:** Like `ssddanbrown/htmldiff`, this crate outputs raw diff HTML preserving input tags and attributes. Callers displaying diffs of untrusted HTML must sanitize the output (for example with `laravel-rust-purifier`, matching BookStack's `PageRevisionController`).
- **Attribute-level diffing on ordinary tags:** Attribute changes on tags classified by `is_tag` (all tags except lowercase `<img`-prefixed tokens) are ignored by design (matching upstream `MatchFinder.php:74`).
- **Arbitrary PCRE extensions:** Only `/` receives delimiter interpretation (strings not matching `/body/flags`, such as `#abc#`, are compiled directly as raw Rust `regex` patterns); lookarounds, backreferences, and unsupported flags are rejected in favor of linear-time `regex`.
