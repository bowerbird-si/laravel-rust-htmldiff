# Migrating from PHP

Replace ssddanbrown/htmldiff calls with the Rust builder, and check regex syntax, resource limits, and error handling before switching.

## Replace calls

```php
use Ssddanbrown\HtmlDiff\Diff;

$html = Diff::excecute($old, $new);
$diff = new Diff($old, $new);
$diff->ignoreWhitespaceDifferences = false;
$configured = $diff->build();
```

```rust
use laravel_rust_htmldiff::Diff;

let html = Diff::execute(old, new)?;
let configured = Diff::new(old, new)
    .ignore_whitespace_differences(false)
    .build()?;
```

| PHP | Rust |
| --- | --- |
| `Diff::excecute($old, $new)` | `Diff::execute(old, new)?` |
| `new Diff($old, $new)` | `Diff::new(old, new)` |
| `$diff->repeatingWordsAccuracy = 0.5` | `diff.repeating_words_accuracy(0.5)` |
| `$diff->ignoreWhitespaceDifferences = false` | `diff.ignore_whitespace_differences(false)` |
| `$diff->orphanMatchThreshold = 0.2` | `diff.orphan_match_threshold(0.2)` |
| `$diff->addBlockExpression($pattern)` | `diff.add_block_expression(pattern)` |
| `$diff->build()` | `diff.build()?` |
| `WordSplitter::convertHtmlToListOfWords($text, $patterns)` | `WordSplitter::convert_html_to_list_of_words(text, patterns)?` |

## Deliberate differences

- A Rust builder borrows its original inputs. You can call `build()` repeatedly and get the same
  result. Both entry points return a `Result` and validate numeric ranges, patterns, and byte
  limits before returning equal input unchanged. Token and comparison limits apply to unequal
  inputs.
- Accepted patterns are raw Rust regexes or `/pattern/flags` with `i`, `m`, `s`, `u`, and `x`.
  Only slash delimiters are recognized. Rewrite lookarounds and backreferences as supported
  patterns or group those spans before diffing. Use explicit ASCII classes like `[0-9]` if
  you previously relied on PHP's non-Unicode shorthand classes.
- Grouping uses UTF-8 start and end byte offsets and ignores zero-width matches. A multibyte
  block may therefore tokenize differently from PHP. Test those patterns against real inputs.
- Word splitting uses Unicode 16 categories rather than the pinned PHP oracle's Unicode 15.1
  categories. Check token boundaries if your inputs include newly assigned characters such as
  `U+1C89` or `U+0897`.
- PHP's public algorithm internals are private to the Rust crate. Inspect tokenization with
  `WordSplitter` and generate diffs through `Diff`.
- PHP's stdout debug helpers have no equivalent. Inspect the builder with `Debug` and handle
  failures through `HtmlDiffError`.

Both versions preserve input markup. If your application displays an untrusted HTML diff, filter the
output with [laravel-rust-purifier](https://oss.bowerbird.si/purifier/) before rendering it.

## Next steps

- Review resource bounds and HTML sanitization in [Security and limits](security.md).
- Copy tested Rust and Laravel recipes from the [Cookbook](cookbook.md).
- Look up every `HtmlDiffError` variant in [Troubleshooting](troubleshooting.md).
