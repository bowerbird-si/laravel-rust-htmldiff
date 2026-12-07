//! Generate visual HTML diffs for Laravel for Rust. For standalone use, depend on
//! `laravel-rust-htmldiff-core`.
//!
//! ```
//! use laravel_rust_htmldiff::Diff;
//! assert_eq!(Diff::execute("Draft", "Published")?,
//!     r#"<del class="diffmod">Draft</del><ins class="diffmod">Published</ins>"#);
//! # Ok::<(), laravel_rust_htmldiff::HtmlDiffError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// Typed configuration and service registration for Laravel for Rust.
pub mod laravel;

pub use laravel::{HtmlDiff, HtmlDiffConfig, HtmlDiffServiceProvider};
pub use laravel_rust_htmldiff_core::*;

/// The version of this Rust adapter. There is no PHP equivalent.
///
/// ```
/// assert!(!laravel_rust_htmldiff::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
