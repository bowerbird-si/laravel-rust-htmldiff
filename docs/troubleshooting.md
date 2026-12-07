# Troubleshooting

Look up every `HtmlDiffError` variant and fix block-expression syntax, overlapping matches, resource limits, whitespace diffs and HTML sanitization issues.

## Error reference (`HtmlDiffError`)

| Variant | Formatted message | Cause | Fix |
| --- | --- | --- | --- |
| `InvalidOption { name, message }` | `invalid option {name}: {message}` | `repeating_words_accuracy` or `orphan_match_threshold` is `NaN`, infinite, or outside `0.0..=1.0` | Pass a finite `f64` in `0.0..=1.0` |
| `BlockExpressionTooLong { actual, max }` | `block expression contains {actual} bytes, exceeding the limit of {max}` | Raw pattern (including `/.../` delimiters and flags) exceeds `max_block_expression_bytes` (default 4 KiB) | Shorten the pattern or raise `Limits::with_max_block_expression_bytes` for trusted config |
| `InvalidBlockExpression { expression, message }` | `invalid block expression {expression:?}: {message}` | Unsupported PCRE syntax (lookarounds, backreferences), unknown flag, syntax error, or compiled regex exceeds `regex_size_limit` | Use Rust regex syntax or `/pattern/imsux` within `Limits::regex_size_limit` |
| `OverlappingBlockExpression { expression, offset }` | `overlapping block expression {expression:?} at byte {offset}` | Two block expression matches start at the exact same UTF-8 byte offset | Narrow or combine the competing patterns so they never start at the same byte offset |
| `InputTooLarge { side, actual, max }` | `{side} input contains {actual} bytes, exceeding the limit of {max}` | `old`, `new`, or `text` exceeds `max_input_bytes` (default 4 MiB) | Diff smaller document sections or raise `max_input_bytes` for trusted inputs |
| `TooManyTokens { side, actual, max }` | `{side} input reached {actual} tokens, exceeding the limit of {max}` | Tokenization reached `max_tokens + 1` (default 500,000 per revision) | Split large revisions by section or raise `max_tokens` for trusted inputs |
| `TooManyBlockExpressions { actual, max }` | `{actual} block expressions exceed the limit of {max}` | More than `max_block_expressions` patterns added (default 64) | Consolidate patterns or raise `max_block_expressions` |
| `WorkBudgetExceeded { max }` | `matching exceeded the work budget of {max} candidate comparisons` | Matcher exceeded `max_match_comparisons` (default 10,000,000) across all passes | Lower `repeating_words_accuracy`, split repetitive inputs, or fall back to a non-diff view |

## Common symptoms and fixes

### `InvalidBlockExpression` when porting a PHP PCRE block expression

- **Cause:** `laravel-rust-htmldiff` compiles block patterns with Rust's `regex` crate. It accepts raw Rust regexes or slash-delimited `/pattern/flags` with only `i`, `m`, `s`, `u`, and `x`. Other PCRE delimiters (`#...#`, `~...~`) are treated as literal characters, unsupported flags (such as `/A`) and PCRE features such as lookarounds (`(?=...)`) or backreferences (`\1`) are rejected, and patterns exceeding `regex_size_limit` (default 1 MiB) fail compilation.
- **Fix:** Rewrite patterns using slash delimiters (`/pattern/imsux`) or plain Rust regex syntax without lookarounds or backreferences, and use explicit ASCII ranges like `[0-9]` if you relied on PHP's non-Unicode `\d`.

### `OverlappingBlockExpression` at a shared byte offset

- **Cause:** Two block expressions matched spans starting at the same UTF-8 byte offset (for example, adding both `"été"` and `"é"` against `"a été"` produces `OverlappingBlockExpression { expression: "é", offset: 2 }`).
- **Fix:** Merge overlapping patterns into one alternation or anchor them so no two patterns can match starting at the same byte offset. Note that empty zero-width matches (such as `"^"`) are skipped rather than causing overlaps.

### `InvalidOption`, `BlockExpressionTooLong`, `InvalidBlockExpression`, or `InputTooLarge` fires even when `old == new`

- **Cause:** `Diff::build()` validates options, block expression count/length/compilation, and both input byte lengths **before** checking `old == new`. Token limits (`TooManyTokens`) and comparison budgets (`WorkBudgetExceeded`) apply only when the two revisions differ.
- **Fix:** Treat configuration errors (`InvalidOption`, `InvalidBlockExpression`, `BlockExpressionTooLong`, `TooManyBlockExpressions`) as setup bugs and check them during startup or tests.

### `WorkBudgetExceeded` on long or repetitive HTML pages

- **Cause:** Highly repetitive tokens (for example long tables or repeated words) can generate millions of candidate comparisons in `MatchFinder::find_match`, hitting the default `max_match_comparisons` cap of 10,000,000. On `WorkBudgetExceeded`, no partial diff is returned.
- **Fix:** Lower `repeating_words_accuracy` (discarding overly frequent matching keys), split long pages into smaller sections before diffing, or catch `WorkBudgetExceeded` and fall back to a non-diff revision view. See [Cookbook recipe 5](cookbook.md#5-bound-untrusted-revisions-and-handle-workbudgetexceeded).

### Changes between spaces and `&nbsp;` are ignored (or unexpectedly highlighted)

- **Cause:** `ignore_whitespace_differences` defaults to `true`, treating whitespace-only tokens—including literal `&nbsp;`—as equal.
- **Fix:** Call `.ignore_whitespace_differences(false)` on `Diff` (or `HtmlDiffConfig::new().with_ignore_whitespace_differences(false)` in Laravel) when you want whitespace and `&nbsp;` edits highlighted as `del.diffmod` / `ins.diffmod`.

### Multibyte text or newly assigned Unicode characters split differently from PHP

- **Cause:** Rust groups block spans on UTF-8 byte boundaries and uses Unicode 16 word categories, whereas the pinned PHP 8.4 oracle uses PCRE2 10.44 with Unicode 15.1 (so characters such as `U+1C89` or `U+0897` can split differently).
- **Fix:** Inspect exact token boundaries on real inputs with `WordSplitter::convert_html_to_list_of_words` before shipping custom block expressions.

### Rendered diff includes unsafe user HTML or scripts from a deleted revision

- **Cause:** `laravel-rust-htmldiff` preserves HTML tags and attributes from **both** revisions (including removed markup inside `<del>`). It is not an HTML sanitizer.
- **Fix:** Always pass the final diff HTML through [`laravel-rust-purifier`](https://oss.bowerbird.si/purifier/) configured to allow `ins` and `del` elements and the diff CSS classes (`diffins`, `diffdel`, `diffmod`, `mod`) before rendering untrusted revisions. See [Security and limits](security.md).

## Next steps

- Review all resource caps and sanitization rules in [Security and limits](security.md).
- Copy tested builder and Laravel recipes from the [Cookbook](cookbook.md).
- Compare PHP calls and regex syntax in [Migrating from PHP](migrating-from-php.md).
