# Cookbook

Worked, test-backed recipes for revision diffs, block-expression grouping, whitespace options, Laravel services, resource bounds and HTML sanitization.

The Rust examples mirror [`examples/quickstart.rs`](https://github.com/bowerbird-si/laravel-rust-htmldiff/blob/main/crates/laravel-rust-htmldiff/examples/quickstart.rs), [`crates/core/src/contracts.rs`](https://github.com/bowerbird-si/laravel-rust-htmldiff/blob/main/crates/core/src/contracts.rs), and [`tests/service.rs`](https://github.com/bowerbird-si/laravel-rust-htmldiff/blob/main/crates/laravel-rust-htmldiff/tests/service.rs).

## 1. Visual revision diff and CSS styling

`Diff::execute` compares two HTML strings with default options and wraps changes in `<ins>` and `<del>` elements carrying `ssddanbrown/htmldiff`'s CSS classes:

```rust
use laravel_rust_htmldiff::{Diff, HtmlDiffError};

fn compare_paragraphs() -> Result<String, HtmlDiffError> {
    let old = "<p>Submit the report on Tuesday.</p>";
    let new = "<p>Submit the report on Friday.</p>";
    let html = Diff::execute(old, new)?;
    assert_eq!(
        html,
        r#"<p>Submit the report on <del class="diffmod">Tuesday.</del><ins class="diffmod">Friday.</ins></p>"#
    );
    Ok(html)
}
```

Pair the output with a stylesheet targeting the diff classes:

```css
ins.diffins, ins.diffmod { background: #dcfce7; text-decoration: none; }
del.diffdel, del.diffmod { background: #fee2e2; text-decoration: line-through; }
ins.mod { background: #fef9c3; text-decoration: none; }
```

- `ins.diffins` marks inserted text, `del.diffdel` marks removed text.
- `del.diffmod` + `ins.diffmod` mark an in-place replacement.
- `ins.mod` marks selected formatting-only changes.

## 2. Group dates or structured tokens with block expressions

Pass raw Rust regexes or slash-delimited `/pattern/flags` (`i`, `m`, `s`, `u`, `x`) to `add_block_expression` so structured spans replace as a single unit. Because `Diff::new` borrows its inputs, you can call `build()` repeatedly on the same builder:

```rust
use laravel_rust_htmldiff::{Diff, HtmlDiffError};

fn diff_dates() -> Result<String, HtmlDiffError> {
    let mut diff = Diff::new("x 1 Jan 2026", "x 2 Jan 2026");
    diff.add_block_expression(r"/[0-9]{1,2} (Jan|Feb) [0-9]{4}/");

    let first = diff.build()?;
    let second = diff.build()?;
    assert_eq!(first, second);
    assert_eq!(
        first,
        r#"x<del class="diffmod"> 1 Jan 2026</del><ins class="diffmod"> 2 Jan 2026</ins>"#
    );
    Ok(first)
}
```

Use explicit ASCII ranges such as `[0-9]` when matching PHP's non-Unicode `\d`, since Rust regex shorthand classes match Unicode digits by default.

## 3. Show whitespace edits and tune noisy matches

By default `ignore_whitespace_differences` is `true`, so `"tom jerry"` and `"tom&nbsp;jerry"` match without a diff. Disable it when spacing changes matter, or tune `repeating_words_accuracy` and `orphan_match_threshold` for long repetitive documents:

```rust
use laravel_rust_htmldiff::{Diff, HtmlDiffError};

fn strict_whitespace() -> Result<String, HtmlDiffError> {
    let html = Diff::new("tom jerry", "tom&nbsp;jerry")
        .ignore_whitespace_differences(false)
        .build()?;
    assert_eq!(
        html,
        r#"tom<del class="diffmod">&nbsp;</del><ins class="diffmod">&nbsp;</ins>jerry"#
    );

    let tuned = Diff::new("one match here", "a match there")
        .repeating_words_accuracy(0.5)
        .orphan_match_threshold(0.2)
        .build()?;
    Ok(tuned)
}
```

Both `repeating_words_accuracy` and `orphan_match_threshold` must be finite values in `0.0..=1.0`, or `build()` returns `HtmlDiffError::InvalidOption`.

## 4. Share app-wide defaults in Laravel for Rust

Register `HtmlDiffServiceProvider` and configure a typed `HtmlDiffConfig` once in `with_config`. Every `app.resolve::<HtmlDiff>().await` call returns the same shared singleton:

```rust
use laravel::Application;
use laravel_rust_htmldiff::{HtmlDiff, HtmlDiffConfig, HtmlDiffError, HtmlDiffServiceProvider, Limits};

async fn laravel_revision_diff(old: &str, new: &str) -> Result<String, HtmlDiffError> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(HtmlDiffServiceProvider);
        })
        .with_config(|config, _| {
            config.set(
                HtmlDiffConfig::new()
                    .with_ignore_whitespace_differences(false)
                    .with_block_expressions([r"/[0-9]{1,2} (Jan|Feb) [0-9]{4}/"])
                    .with_limits(
                        Limits::new()
                            .with_max_input_bytes(512 * 1024)
                            .with_max_tokens(100_000),
                    ),
            );
        })
        .create();

    let differ = app.resolve::<HtmlDiff>().await;
    differ.diff(old, new)
}
```

You can also call `HtmlDiffConfig::new().diff(old, new)` directly outside the container without instantiating `Application`.

## 5. Bound untrusted revisions and handle `WorkBudgetExceeded`

For user-edited pages, enforce explicit `Limits` and degrade gracefully instead of propagating an internal error when a repetitive revision hits a limit:

```rust
use laravel_rust_htmldiff::{Diff, HtmlDiffError, Limits};

fn diff_or_fallback(old: &str, new: &str) -> Result<Option<String>, HtmlDiffError> {
    let limits = Limits::new()
        .with_max_input_bytes(256 * 1024)
        .with_max_tokens(50_000)
        .with_max_match_comparisons(250_000);

    match Diff::new(old, new).limits(limits).build() {
        Ok(html) => Ok(Some(html)),
        Err(
            HtmlDiffError::InputTooLarge { .. }
            | HtmlDiffError::TooManyTokens { .. }
            | HtmlDiffError::WorkBudgetExceeded { .. },
        ) => Ok(None), // Show a plain side-by-side or non-diff revision view.
        Err(other) => Err(other),
    }
}
```

Lowering `repeating_words_accuracy` (for example to `0.5` or `0.0`) also reduces candidate comparisons on repetitive documents. Reserve `Limits::unlimited()` strictly for trusted inputs.

## 6. Inspect tokenization and sanitize untrusted output

Use `WordSplitter` to debug how a block expression groups HTML tokens before wiring it into a revision view:

```rust
use laravel_rust_htmldiff::{HtmlDiffError, Limits, WordSplitter};

fn inspect_tokens() -> Result<Vec<String>, HtmlDiffError> {
    let limits = Limits::new().with_max_tokens(100);
    let tokens = WordSplitter::convert_html_to_list_of_words_with_limits(
        "a été b",
        &["été"],
        &limits,
    )?;
    assert_eq!(tokens, ["a", " été", " ", "b"]);
    Ok(tokens)
}
```

Remember that `Diff::build` preserves input HTML tags and attributes from **both** revisions—including removed content inside `<del>`. Before rendering diffs of untrusted HTML in a browser, pass the result through [`laravel-rust-purifier`](https://oss.bowerbird.si/purifier/) configured to allow `ins` and `del` elements and the diff classes (`diffins`, `diffdel`, `diffmod`, `mod`).

## Next steps

- Review security boundaries and all default caps in [Security and limits](security.md).
- Look up every `HtmlDiffError` variant and fix in [Troubleshooting](troubleshooting.md).
- Compare PHP calls and regex behavior in [Migrating from PHP](migrating-from-php.md).
