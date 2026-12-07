# 0001: Rust API shape and core/adapter crate split

- **Date:** 2026-12-07
- **Status:** Accepted
- **Linear:** GIN-4922

## Context

`ssddanbrown/htmldiff` `v2.0.0` is a framework-free MIT PHP library used by BookStack (and Laravel applications generally) to generate visual `<ins>`/`<del>` HTML diffs. Under `bowerbird-si` package standards, `laravel-rust-*` ports keep framework-independent logic in a `-core` crate and expose a thin Laravel for Rust adapter crate.

## Decision

1. **Two workspace crates:**
   - `crates/core` (`laravel-rust-htmldiff-core`): pure Rust implementation depending only on `regex` and `thiserror`. Internal PHP algorithm types (`Action`, `Mode`, `DiffMatch`, `Operation`, `MatchOptions`, `MatchFinder`, `Utils`) remain `pub(crate)` rather than public API.
   - `crates/laravel-rust-htmldiff` (`laravel-rust-htmldiff`): re-exports `laravel-rust-htmldiff-core` and adds a thin `laravel` module (`HtmlDiffConfig` with `Default`/`new`/fluent setters, `HtmlDiff`, `HtmlDiffServiceProvider`) integrating with `laravel-rust` 0.2.
2. **Fallible, reusable, bounded Rust API:**
   - Spell the static helper `Diff::execute(old, new) -> Result<String, HtmlDiffError>` (documenting PHP's `Diff::excecute` spelling) and keep `Diff::build(&self) -> Result<String, HtmlDiffError>` reusable without mutating or clearing borrowed inputs.
   - Validate numeric options (`0.0..=1.0`, finite), block expressions, and byte limits up front before the equal-input fast path.
   - Provide `Limits` (`#[non_exhaustive]`) with safe defaults (4 MiB per side, 500k tokens per side, 64 block expressions, 1 MiB regex size and DFA cache limits, and 10,000,000 match-comparison work budget) plus `Limits::unlimited()`.
3. **Linear-time regexes and UTF-8-safe block spans:**
   - Compile every block expression through Rust's `regex` crate with explicit size and DFA limits, supporting both raw Rust regex syntax and PHP `/pattern/flags` (`i`, `m`, `s`, `u`, `x`) while rejecting lookarounds, backreferences, and unknown flags.
   - Match block locations at UTF-8 character start byte offsets using exact UTF-8 byte end spans and ignore zero-width matches, preventing mid-codepoint slicing or unbounded EOF grouping.

## Consequences

- Downstream consumers that do not use `laravel-rust` can depend on `laravel-rust-htmldiff-core` or `laravel-rust-htmldiff` cleanly with deterministic resource bounds and zero hidden panics.
- Deliberate deviations from PHP (`pcre_block_expressions`, `block_expressions_utf8_and_zero_width`, `limits_and_builder_lifecycle`, `internal.algorithm_types`, `debug_printers`) are documented explicitly in `parity.toml` and `design/SPEC.md`.
