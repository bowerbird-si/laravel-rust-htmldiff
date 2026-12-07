//! Show the changed deadline in two revisions of the same HTML paragraph.

use laravel_rust_htmldiff::{Diff, HtmlDiffError};

fn main() -> Result<(), HtmlDiffError> {
    let old = "<p>Submit the report on Tuesday.</p>";
    let new = "<p>Submit the report on Friday.</p>";
    println!("{}", Diff::execute(old, new)?);
    Ok(())
}
