/// Resource bounds for a single diff or tokenization call. PHP has no equivalent.
///
/// ```
/// use laravel_rust_htmldiff_core::Limits;
/// let limits = Limits::new().with_max_tokens(100);
/// assert_eq!(limits.max_tokens(), 100);
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Maximum UTF-8 bytes per input.
    pub max_input_bytes: usize,
    /// Maximum number of tokens per input.
    pub max_tokens: usize,
    /// Maximum number of block expressions.
    pub max_block_expressions: usize,
    /// Maximum raw UTF-8 bytes per block expression, including delimiters and flags.
    pub max_block_expression_bytes: usize,
    /// Maximum compiled size per block expression.
    pub regex_size_limit: usize,
    /// Maximum DFA cache size per block expression.
    pub regex_dfa_size_limit: usize,
    /// Maximum candidate occurrence checks across all matching passes in one diff.
    pub max_match_comparisons: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            max_input_bytes: 4 * 1024 * 1024,
            max_tokens: 500_000,
            max_block_expressions: 64,
            max_block_expression_bytes: 4 * 1024,
            regex_size_limit: 1024 * 1024,
            regex_dfa_size_limit: 1024 * 1024,
            max_match_comparisons: 10_000_000,
        }
    }
}

macro_rules! limit_accessors {
    ($field:ident, $setter:ident, $description:literal, $example:literal) => {
        #[doc = concat!("Returns the configured ", $description, " (Rust-only).")]
        #[doc = ""]
        #[doc = "```"]
        #[doc = "use laravel_rust_htmldiff_core::Limits;"]
        #[doc = "let limits = Limits::new();"]
        #[doc = concat!("assert_eq!(limits.", stringify!($field), "(), limits.", stringify!($field), ");")]
        #[doc = "```"]
        #[must_use]
        pub fn $field(&self) -> usize {
            self.$field
        }

        #[doc = concat!("Sets the ", $description, " (Rust-only).")]
        #[doc = ""]
        #[doc = "```"]
        #[doc = "use laravel_rust_htmldiff_core::Limits;"]
        #[doc = concat!("let limits = Limits::new().", stringify!($setter), "(", $example, ");")]
        #[doc = concat!("assert_eq!(limits.", stringify!($field), "(), ", $example, ");")]
        #[doc = "```"]
        #[must_use]
        pub fn $setter(mut self, value: usize) -> Self {
            self.$field = value;
            self
        }
    };
}

impl Limits {
    /// Creates the default limits (Rust-only).
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::Limits;
    /// assert_eq!(Limits::new(), Limits::default());
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Disables the crate's limits (analogous to PHP's unbounded input).
    ///
    /// Use only with trusted inputs. The regex engine still applies its own implementation limits.
    ///
    /// ```
    /// use laravel_rust_htmldiff_core::Limits;
    /// assert_eq!(Limits::unlimited().max_input_bytes(), usize::MAX);
    /// ```
    #[must_use]
    pub fn unlimited() -> Self {
        Self {
            max_input_bytes: usize::MAX,
            max_tokens: usize::MAX,
            max_block_expressions: usize::MAX,
            max_block_expression_bytes: usize::MAX,
            regex_size_limit: usize::MAX,
            regex_dfa_size_limit: usize::MAX,
            max_match_comparisons: usize::MAX,
        }
    }

    limit_accessors!(
        max_input_bytes,
        with_max_input_bytes,
        "maximum bytes per input",
        "1024"
    );
    limit_accessors!(max_tokens, with_max_tokens, "maximum tokens per input", "100");
    limit_accessors!(
        max_block_expressions,
        with_max_block_expressions,
        "maximum block expression count",
        "4"
    );
    limit_accessors!(
        max_block_expression_bytes,
        with_max_block_expression_bytes,
        "maximum raw bytes per block expression",
        "256"
    );
    limit_accessors!(
        regex_size_limit,
        with_regex_size_limit,
        "compiled regex size limit",
        "8192"
    );
    limit_accessors!(
        regex_dfa_size_limit,
        with_regex_dfa_size_limit,
        "regex DFA cache size limit",
        "8192"
    );
    limit_accessors!(
        max_match_comparisons,
        with_max_match_comparisons,
        "candidate occurrence check limit",
        "1000"
    );

    pub(crate) fn check_input(&self, side: &'static str, text: &str) -> Result<(), HtmlDiffError> {
        if text.len() > self.max_input_bytes {
            return Err(HtmlDiffError::InputTooLarge {
                side,
                actual: text.len(),
                max: self.max_input_bytes,
            });
        }
        Ok(())
    }
}

/// Failures from diffing or tokenization, including typed equivalents of PHP block errors.
///
/// ```
/// use laravel_rust_htmldiff_core::{Diff, HtmlDiffError};
/// assert!(matches!(Diff::new("x", "y").orphan_match_threshold(2.0).build(),
///     Err(HtmlDiffError::InvalidOption { .. })));
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum HtmlDiffError {
    /// A numeric option is not finite or is outside its supported range.
    #[error("invalid option {name}: {message}")]
    InvalidOption {
        /// The Rust option name.
        name: &'static str,
        /// Why the option was rejected.
        message: &'static str,
    },
    /// A block expression exceeds the raw byte limit.
    #[error("block expression contains {actual} bytes, exceeding the limit of {max}")]
    BlockExpressionTooLong {
        /// The supplied raw pattern length in UTF-8 bytes.
        actual: usize,
        /// The configured maximum length.
        max: usize,
    },
    /// A pattern or flag cannot be compiled with the configured regex settings.
    #[error("invalid block expression {expression:?}: {message}")]
    InvalidBlockExpression {
        /// The original pattern string.
        expression: String,
        /// Why the pattern was rejected.
        message: String,
    },
    /// More than one block match starts at the same offset.
    #[error("overlapping block expression {expression:?} at byte {offset}")]
    OverlappingBlockExpression {
        /// The pattern that produced the duplicate start.
        expression: String,
        /// The shared start byte offset.
        offset: usize,
    },
    /// The input exceeds the byte limit.
    #[error("{side} input contains {actual} bytes, exceeding the limit of {max}")]
    InputTooLarge {
        /// Which input failed (`"old"`, `"new"`, or `"text"` when splitting directly).
        side: &'static str,
        /// The input length in UTF-8 bytes.
        actual: usize,
        /// The configured maximum length.
        max: usize,
    },
    /// The splitter reached the first token count beyond the limit.
    #[error("{side} input reached {actual} tokens, exceeding the limit of {max}")]
    TooManyTokens {
        /// Which input failed (`"old"`, `"new"`, or `"text"` when splitting directly).
        side: &'static str,
        /// The token count when the limit was exceeded.
        actual: usize,
        /// The configured maximum count.
        max: usize,
    },
    /// Too many block expressions were supplied.
    #[error("{actual} block expressions exceed the limit of {max}")]
    TooManyBlockExpressions {
        /// The supplied number of patterns.
        actual: usize,
        /// The configured maximum count.
        max: usize,
    },
    /// The matcher would exceed the per-build candidate comparison limit.
    #[error("matching exceeded the work budget of {max} candidate comparisons")]
    WorkBudgetExceeded {
        /// The configured maximum number of candidate comparisons.
        max: usize,
    },
}
