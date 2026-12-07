use ::laravel::{
    config::{Config, Env},
    container::Registrar,
    foundation::ServiceProvider,
};

use crate::{Diff, HtmlDiffError, Limits};

/// The application defaults for PHP's `Diff` options, plus Rust resource limits.
///
/// ```
/// use laravel_rust_htmldiff::HtmlDiffConfig;
/// let config = HtmlDiffConfig::new().with_ignore_whitespace_differences(false);
/// assert!(!config.ignore_whitespace_differences());
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub struct HtmlDiffConfig {
    repeating_words_accuracy: f64,
    ignore_whitespace_differences: bool,
    orphan_match_threshold: f64,
    block_expressions: Vec<String>,
    limits: Limits,
}

impl Default for HtmlDiffConfig {
    fn default() -> Self {
        Self {
            repeating_words_accuracy: 1.0,
            ignore_whitespace_differences: true,
            orphan_match_threshold: 0.0,
            block_expressions: Vec::new(),
            limits: Limits::default(),
        }
    }
}

impl HtmlDiffConfig {
    /// Creates a config with the PHP constructor's defaults.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// assert!(HtmlDiffConfig::new().ignore_whitespace_differences());
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets PHP's `repeatingWordsAccuracy`.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// let config = HtmlDiffConfig::new().with_repeating_words_accuracy(0.5);
    /// assert_eq!(config.repeating_words_accuracy(), 0.5);
    /// ```
    #[must_use]
    pub fn with_repeating_words_accuracy(mut self, value: f64) -> Self {
        self.repeating_words_accuracy = value;
        self
    }

    /// Reads PHP's `repeatingWordsAccuracy` setting.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// assert_eq!(HtmlDiffConfig::new().repeating_words_accuracy(), 1.0);
    /// ```
    #[must_use]
    pub fn repeating_words_accuracy(&self) -> f64 {
        self.repeating_words_accuracy
    }

    /// Sets PHP's `ignoreWhitespaceDifferences`.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// let config = HtmlDiffConfig::new().with_ignore_whitespace_differences(false);
    /// assert!(!config.ignore_whitespace_differences());
    /// ```
    #[must_use]
    pub fn with_ignore_whitespace_differences(mut self, ignore: bool) -> Self {
        self.ignore_whitespace_differences = ignore;
        self
    }

    /// Reads PHP's `ignoreWhitespaceDifferences` setting.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// assert!(HtmlDiffConfig::new().ignore_whitespace_differences());
    /// ```
    #[must_use]
    pub fn ignore_whitespace_differences(&self) -> bool {
        self.ignore_whitespace_differences
    }

    /// Sets PHP's `orphanMatchThreshold`.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// let config = HtmlDiffConfig::new().with_orphan_match_threshold(0.25);
    /// assert_eq!(config.orphan_match_threshold(), 0.25);
    /// ```
    #[must_use]
    pub fn with_orphan_match_threshold(mut self, value: f64) -> Self {
        self.orphan_match_threshold = value;
        self
    }

    /// Reads PHP's `orphanMatchThreshold` setting.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// assert_eq!(HtmlDiffConfig::new().orphan_match_threshold(), 0.0);
    /// ```
    #[must_use]
    pub fn orphan_match_threshold(&self) -> f64 {
        self.orphan_match_threshold
    }

    /// Appends a pattern as in PHP's `addBlockExpression`.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// let config = HtmlDiffConfig::new().with_block_expression(r"\d+ Jan");
    /// assert_eq!(config.block_expressions(), [r"\d+ Jan"]);
    /// ```
    #[must_use]
    pub fn with_block_expression(mut self, pattern: impl Into<String>) -> Self {
        self.block_expressions.push(pattern.into());
        self
    }

    /// Replaces all patterns that would be passed to PHP's `addBlockExpression`.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// let config = HtmlDiffConfig::new().with_block_expressions(["Jan", "Feb"]);
    /// assert_eq!(config.block_expressions(), ["Jan", "Feb"]);
    /// ```
    #[must_use]
    pub fn with_block_expressions(mut self, patterns: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.block_expressions = patterns.into_iter().map(Into::into).collect();
        self
    }

    /// Reads the grouping patterns in the order they would be added with PHP's `addBlockExpression`.
    ///
    /// ```
    /// use laravel_rust_htmldiff::HtmlDiffConfig;
    /// assert!(HtmlDiffConfig::new().block_expressions().is_empty());
    /// ```
    #[must_use]
    pub fn block_expressions(&self) -> &[String] {
        &self.block_expressions
    }

    /// Sets Rust-only resource bounds.
    ///
    /// ```
    /// use laravel_rust_htmldiff::{HtmlDiffConfig, Limits};
    /// let config = HtmlDiffConfig::new().with_limits(Limits::new().with_max_tokens(100));
    /// assert_eq!(config.limits().max_tokens(), 100);
    /// ```
    #[must_use]
    pub fn with_limits(mut self, limits: Limits) -> Self {
        self.limits = limits;
        self
    }

    /// Reads the configured Rust resource bounds.
    ///
    /// ```
    /// use laravel_rust_htmldiff::{HtmlDiffConfig, Limits};
    /// assert_eq!(HtmlDiffConfig::new().limits(), &Limits::default());
    /// ```
    #[must_use]
    pub fn limits(&self) -> &Limits {
        &self.limits
    }

    /// Runs PHP's `Diff::build` equivalent with this configuration.
    ///
    /// ```
    /// use laravel_rust_htmldiff::{HtmlDiffConfig, HtmlDiffError};
    /// assert_eq!(HtmlDiffConfig::new().diff("Same", "Same")?, "Same");
    /// # Ok::<(), HtmlDiffError>(())
    /// ```
    pub fn diff(&self, old_html: &str, new_html: &str) -> Result<String, HtmlDiffError> {
        let mut diff = Diff::new(old_html, new_html);
        diff.repeating_words_accuracy(self.repeating_words_accuracy)
            .ignore_whitespace_differences(self.ignore_whitespace_differences)
            .orphan_match_threshold(self.orphan_match_threshold)
            .limits(self.limits.clone());
        for pattern in &self.block_expressions {
            diff.add_block_expression(pattern.as_str());
        }
        diff.build()
    }
}

/// Application-scoped service that calls the equivalent of PHP's `Diff::build`.
///
/// ```
/// use laravel_rust_htmldiff::{HtmlDiff, HtmlDiffConfig};
/// let service = HtmlDiff::new(HtmlDiffConfig::new());
/// assert_eq!(service.diff("Same", "Same")?, "Same");
/// # Ok::<(), laravel_rust_htmldiff::HtmlDiffError>(())
/// ```
#[derive(Clone, Debug)]
pub struct HtmlDiff {
    config: HtmlDiffConfig,
}

impl HtmlDiff {
    /// Creates a service with the supplied application defaults.
    ///
    /// ```
    /// use laravel_rust_htmldiff::{HtmlDiff, HtmlDiffConfig};
    /// let service = HtmlDiff::new(HtmlDiffConfig::new());
    /// assert!(service.config().ignore_whitespace_differences());
    /// ```
    #[must_use]
    pub fn new(config: HtmlDiffConfig) -> Self {
        Self { config }
    }

    /// Returns the defaults used for every PHP-style `Diff` build.
    ///
    /// ```
    /// use laravel_rust_htmldiff::{HtmlDiff, HtmlDiffConfig};
    /// let config = HtmlDiffConfig::new().with_ignore_whitespace_differences(false);
    /// let service = HtmlDiff::new(config);
    /// assert!(!service.config().ignore_whitespace_differences());
    /// ```
    #[must_use]
    pub fn config(&self) -> &HtmlDiffConfig {
        &self.config
    }

    /// Runs PHP's `Diff::build` equivalent, returning unsanitized output.
    ///
    /// ```
    /// use laravel_rust_htmldiff::{HtmlDiff, HtmlDiffConfig, HtmlDiffError};
    /// let service = HtmlDiff::new(HtmlDiffConfig::new());
    /// assert_eq!(service.diff("<p>Same</p>", "<p>Same</p>")?, "<p>Same</p>");
    /// # Ok::<(), HtmlDiffError>(())
    /// ```
    pub fn diff(&self, old_html: &str, new_html: &str) -> Result<String, HtmlDiffError> {
        self.config.diff(old_html, new_html)
    }
}

/// Seeds default config and binds one `HtmlDiff` per Laravel application. PHP has no provider.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_htmldiff::HtmlDiffServiceProvider;
/// let _builder = Application::configure().with_providers(|providers| {
///     providers.add(HtmlDiffServiceProvider);
/// });
/// ```
pub struct HtmlDiffServiceProvider;

impl ServiceProvider for HtmlDiffServiceProvider {
    fn config(&self, config: &mut Config, _: &Env) {
        if config.get::<HtmlDiffConfig>().is_none() {
            config.set(HtmlDiffConfig::new());
        }
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app| async move {
            let config = app.config().get::<HtmlDiffConfig>().cloned().unwrap_or_default();
            Ok(HtmlDiff::new(config))
        });
    }
}
