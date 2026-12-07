// Ported from ssddanbrown/htmldiff v2.0.0 (src/Diff.php, b7bc848b, MIT License).

use std::borrow::Cow;

use crate::{
    HtmlDiffError, Limits, WordSplitter,
    matching::{MatchFinder, MatchOptions, remove_orphans},
    render::render,
    splitter::compile_expressions,
};

/// Reusable builder corresponding to PHP's `Diff`.
///
/// ```
/// use laravel_rust_htmldiff_core::Diff;
/// let mut diff = Diff::new("Enable logging", "Disable logging");
/// diff.ignore_whitespace_differences(false);
/// assert_eq!(diff.build()?, diff.build()?);
/// # Ok::<(), laravel_rust_htmldiff_core::HtmlDiffError>(())
/// ```
#[derive(Clone, Debug)]
pub struct Diff<'a> {
    old_html: &'a str,
    new_html: &'a str,
    options: MatchOptions,
    orphan_match_threshold: f64,
    block_expressions: Vec<Cow<'a, str>>,
    limits: Limits,
}

impl<'a> Diff<'a> {
    /// Creates a builder with the PHP constructor's defaults.
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::Diff;
    /// let diff = Diff::new("Draft", "Published");
    /// assert!(diff.build().is_ok());
    /// ```
    #[must_use]
    pub fn new(old_html: &'a str, new_html: &'a str) -> Self {
        Self {
            old_html,
            new_html,
            options: MatchOptions {
                repeating_words_accuracy: 1.0,
                ignore_whitespace_differences: true,
            },
            orphan_match_threshold: 0.0,
            block_expressions: Vec::new(),
            limits: Limits::default(),
        }
    }

    /// Diffs with default options, equivalent to PHP's `Diff::excecute`.
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::{Diff, HtmlDiffError};
    /// assert_eq!(Diff::execute("Same", "Same")?, "Same");
    /// # Ok::<(), HtmlDiffError>(())
    /// ```
    pub fn execute(old_html: &str, new_html: &str) -> Result<String, HtmlDiffError> {
        Diff::new(old_html, new_html).build()
    }

    /// Sets PHP's `repeatingWordsAccuracy` (defaults to `1.0`).
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::Diff;
    /// let mut diff = Diff::new("a a", "a b");
    /// assert!(diff.repeating_words_accuracy(0.5).build().is_ok());
    /// ```
    pub fn repeating_words_accuracy(&mut self, value: f64) -> &mut Self {
        self.options.repeating_words_accuracy = value;
        self
    }

    /// Sets PHP's `ignoreWhitespaceDifferences` (defaults to `true`).
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::{Diff, HtmlDiffError};
    /// let mut diff = Diff::new("a b", "a  b");
    /// assert!(diff.ignore_whitespace_differences(false).build()?.contains("<del"));
    /// # Ok::<(), HtmlDiffError>(())
    /// ```
    pub fn ignore_whitespace_differences(&mut self, ignore: bool) -> &mut Self {
        self.options.ignore_whitespace_differences = ignore;
        self
    }

    /// Sets PHP's `orphanMatchThreshold` (defaults to `0.0`).
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::Diff;
    /// let mut diff = Diff::new("one match here", "a match there");
    /// assert!(diff.orphan_match_threshold(0.2).build().is_ok());
    /// ```
    pub fn orphan_match_threshold(&mut self, value: f64) -> &mut Self {
        self.orphan_match_threshold = value;
        self
    }

    /// Appends a grouping pattern, like PHP's `addBlockExpression`.
    ///
    /// Accepts raw Rust regexes or `/pattern/flags` with `i`, `m`, `s`, `u`, and `x`.
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::Diff;
    /// let mut diff = Diff::new("Due 1 Jan", "Due 2 Jan");
    /// assert!(diff.add_block_expression(r"/\d+ Jan/").build().is_ok());
    /// ```
    pub fn add_block_expression(&mut self, expression: impl Into<Cow<'a, str>>) -> &mut Self {
        self.block_expressions.push(expression.into());
        self
    }

    /// Sets resource bounds (Rust-only).
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::{Diff, HtmlDiffError, Limits};
    /// let mut diff = Diff::new("too long", "new");
    /// diff.limits(Limits::new().with_max_input_bytes(3));
    /// assert!(matches!(diff.build(), Err(HtmlDiffError::InputTooLarge { .. })));
    /// ```
    pub fn limits(&mut self, limits: Limits) -> &mut Self {
        self.limits = limits;
        self
    }

    /// Generates the annotated HTML, like PHP's `build`, without consuming the inputs.
    ///
    /// Options, patterns, and byte limits are checked even for identical inputs. The result
    /// preserves input HTML and does not sanitize it.
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::{Diff, HtmlDiffError};
    /// let diff = Diff::new("", "new");
    /// assert_eq!(diff.build()?, r#"<ins class="diffins">new</ins>"#);
    /// # Ok::<(), HtmlDiffError>(())
    /// ```
    pub fn build(&self) -> Result<String, HtmlDiffError> {
        for (name, value) in [
            ("repeating_words_accuracy", self.options.repeating_words_accuracy),
            ("orphan_match_threshold", self.orphan_match_threshold),
        ] {
            if !(0.0..=1.0).contains(&value) {
                return Err(HtmlDiffError::InvalidOption {
                    name,
                    message: "must be finite and in 0.0..=1.0",
                });
            }
        }

        let expressions = compile_expressions(&self.block_expressions, &self.limits)?;
        self.limits.check_input("old", self.old_html)?;
        self.limits.check_input("new", self.new_html)?;

        if self.old_html == self.new_html {
            return Ok(self.new_html.to_owned());
        }

        let old = WordSplitter::split(self.old_html, &expressions, &self.limits, "old")?;
        let new = WordSplitter::split(self.new_html, &expressions, &self.limits, "new")?;
        let matches = MatchFinder::new(&old, &new, self.options, self.limits.max_match_comparisons)
            .find_matching_blocks()?;
        Ok(render(
            &old,
            &new,
            remove_orphans(&old, &new, matches, self.orphan_match_threshold),
        ))
    }
}
