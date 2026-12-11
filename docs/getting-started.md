# Getting started

Install the adapter for Laravel for Rust or the framework-free core crate, then compare two revisions and get annotated HTML back as a string.

Use Rust 1.99 or later. The adapter works with Laravel for Rust 0.3. Install the adapter from crates.io.

```sh
cargo add laravel-rust-htmldiff@0.2
# Or standalone without Laravel:
cargo add laravel-rust-htmldiff-core@0.2
```

For a standalone application, substitute `laravel-rust-htmldiff-core` in the command and use
`laravel_rust_htmldiff_core` in the imports below.

```rust
use laravel_rust_htmldiff::{Diff, HtmlDiffError};

fn main() -> Result<(), HtmlDiffError> {
    let old = "<p>Submit the report on Tuesday.</p>";
    let new = "<p>Submit the report on Friday.</p>";
    println!("{}", Diff::execute(old, new)?);
    Ok(())
}
```

```html
<p>Submit the report on <del class="diffmod">Tuesday.</del><ins class="diffmod">Friday.</ins></p>
```

Style `ins.diffins` for additions, `del.diffdel` for removals, and `ins.diffmod` plus `del.diffmod`
for replacements. Some formatting-only changes are marked with `ins.mod`.

## Register the Laravel service

Register `HtmlDiffServiceProvider` when you configure your application. Set a typed
`HtmlDiffConfig` section to override the defaults.

```rust
use laravel::Application;
use laravel_rust_htmldiff::{HtmlDiff, HtmlDiffConfig, HtmlDiffServiceProvider};

let app = Application::configure()
    .with_providers(|providers| {
        providers.add(HtmlDiffServiceProvider);
    })
    .with_config(|config, _| {
        config.set(HtmlDiffConfig::new().with_ignore_whitespace_differences(false));
    })
    .create();

let differ = app.resolve::<HtmlDiff>().await;
let diff = differ.diff("tom jerry", "tom&nbsp;jerry")?;
```

Resolve the service once per consumer. All resolutions in the same application share the configured
instance. For one-off options, use a separate `Diff::new(old, new)` builder.

## Group a date as a single change

In a revision history, you may want a date to appear as one replacement rather than separate changes
to its day and month. Add a block expression before calling `build`.

```rust
use laravel_rust_htmldiff::{Diff, HtmlDiffError};

fn changes(old: &str, new: &str) -> Result<String, HtmlDiffError> {
    Diff::new(old, new)
        .add_block_expression(r"/[0-9]{1,2} (Jan|Feb) [0-9]{4}/")
        .build()
}

let annotated = changes("<p>Due 1 Jan 2026</p>", "<p>Due 12 Feb 2026</p>")?;
```

This groups the preceding space with each date and produces one `del.diffmod` and one
`ins.diffmod`. Filter the resulting HTML if the revisions come from users.

| Option | Default | Effect |
| --- | --- | --- |
| `repeating_words_accuracy` | `1.0` | Lower values discard matching keys that repeat too often. At `0.0`, no keys are kept. |
| `ignore_whitespace_differences` | `true` | Treats whitespace-only tokens as equal, including literal `&nbsp;`. |
| `orphan_match_threshold` | `0.0` | Higher values discard small isolated matches. |
| Block expressions | None | Group pattern matches into a single token. |
| `limits` | `Limits::default()` | Bounds input, tokenization, regex compilation, and candidate comparisons. |

## If a diff fails

- `InvalidOption` means a numeric option is not finite or is outside `0.0..=1.0`.
- `InvalidBlockExpression` means the pattern, its flags, or its compiled size is unsupported.
- `OverlappingBlockExpression` means two matches start at the same byte offset. Narrow the patterns
  so they start at different positions.
- For a resource limit error, compare smaller sections or adjust the bounds for trusted inputs.

## Next steps

- [Cookbook](cookbook.md) — tested recipes for CSS styling, block expressions, whitespace options, Laravel defaults, and resource limits.
- [Security and limits](security.md) — default resource caps and sanitizing untrusted diffs with `laravel-rust-purifier`.
- [Troubleshooting](troubleshooting.md) — full `HtmlDiffError` reference and fixes for regex, overlap, and budget errors.
- [Migrating from PHP](migrating-from-php.md) — side-by-side PHP mapping, pattern syntax, and deliberate differences.
