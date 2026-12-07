//! Generate visual HTML diffs using the tokenization and matching rules of
//! [`ssddanbrown/htmldiff`](https://codeberg.org/danb/HtmlDiff).
//!
//! Input tags and attributes are preserved. Filter the output before displaying diffs of
//! untrusted HTML.
//!
//! ```
//! use laravel_rust_htmldiff_core::Diff;
//!
//! let html = Diff::execute("<p>Draft</p>", "<p>Approved</p>")?;
//! assert_eq!(html, r#"<p><del class="diffmod">Draft</del><ins class="diffmod">Approved</ins></p>"#);
//! # Ok::<(), laravel_rust_htmldiff_core::HtmlDiffError>(())
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod diff;
mod limits;
mod matching;
mod render;
mod splitter;
mod utils;

pub use diff::Diff;
pub use limits::{HtmlDiffError, Limits};
pub use splitter::WordSplitter;

#[cfg(test)]
mod contracts;
