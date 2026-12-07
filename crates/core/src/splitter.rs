use std::collections::{HashMap, hash_map::Entry};
use std::mem;

use regex::{Regex, RegexBuilder};

use crate::{HtmlDiffError, Limits, utils::Utils};

/// Splits HTML into the tokens used by PHP's `WordSplitter`.
///
/// ```
/// use laravel_rust_htmldiff_core::WordSplitter;
/// assert_eq!(WordSplitter::convert_html_to_list_of_words("<p>Hello!</p>", &[])?,
///     ["<p>", "Hello!", "</p>"]);
/// # Ok::<(), laravel_rust_htmldiff_core::HtmlDiffError>(())
/// ```
pub struct WordSplitter;

pub(crate) enum Mode {
    Character,
    Tag,
    Whitespace,
    Entity,
}

impl WordSplitter {
    /// Equivalent to PHP's `convertHtmlToListOfWords`, with default resource limits.
    pub fn convert_html_to_list_of_words(
        text: &str,
        block_expressions: &[&str],
    ) -> Result<Vec<String>, HtmlDiffError> {
        Self::convert_html_to_list_of_words_with_limits(text, block_expressions, &Limits::default())
    }

    /// Like PHP's `convertHtmlToListOfWords`, with caller-supplied resource limits.
    pub fn convert_html_to_list_of_words_with_limits(
        text: &str,
        block_expressions: &[&str],
        limits: &Limits,
    ) -> Result<Vec<String>, HtmlDiffError> {
        let expressions = compile_expressions(block_expressions, limits)?;
        limits.check_input("text", text)?;
        Self::split(text, &expressions, limits, "text")
    }

    pub(crate) fn split(
        text: &str,
        expressions: &[BlockExpression<'_>],
        limits: &Limits,
        side: &'static str,
    ) -> Result<Vec<String>, HtmlDiffError> {
        let mut blocks = HashMap::new();
        for expression in expressions {
            for span in expression.regex.find_iter(text).filter(|span| !span.is_empty()) {
                match blocks.entry(span.start()) {
                    Entry::Vacant(slot) => {
                        slot.insert(span.end());
                    }
                    Entry::Occupied(_) => {
                        return Err(HtmlDiffError::OverlappingBlockExpression {
                            expression: expression.original.to_owned(),
                            offset: span.start(),
                        });
                    }
                }
            }
        }

        let mut splitter = Tokenizer {
            words: Vec::new(),
            current: String::new(),
            mode: Mode::Character,
            last_char_bytes: 1,
            side,
            max_tokens: limits.max_tokens,
        };
        let mut grouping_until = None;
        for (byte_idx, ch) in text.char_indices() {
            if grouping_until.is_some_and(|end| byte_idx >= end) {
                grouping_until = None;
            }
            if let Some(&end) = blocks.get(&byte_idx) {
                grouping_until = Some(end);
            }
            if grouping_until.is_some() {
                splitter.current.push(ch);
                splitter.mode = Mode::Character;
            } else {
                splitter.advance(ch)?;
            }
        }
        splitter.flush()?;
        Ok(splitter.words)
    }
}

struct Tokenizer {
    words: Vec<String>,
    current: String,
    mode: Mode,
    last_char_bytes: usize,
    side: &'static str,
    max_tokens: usize,
}

impl Tokenizer {
    fn flush(&mut self) -> Result<(), HtmlDiffError> {
        if self.current.is_empty() {
            return Ok(());
        }
        if self.words.len() == self.max_tokens {
            return Err(HtmlDiffError::TooManyTokens {
                side: self.side,
                actual: self.words.len() + 1,
                max: self.max_tokens,
            });
        }
        self.words.push(mem::take(&mut self.current));
        Ok(())
    }

    fn start(&mut self, ch: char, mode: Mode) -> Result<(), HtmlDiffError> {
        self.flush()?;
        self.current.push(ch);
        self.mode = mode;
        Ok(())
    }

    fn advance(&mut self, ch: char) -> Result<(), HtmlDiffError> {
        let previous_char_bytes = self.last_char_bytes;
        self.last_char_bytes = ch.len_utf8();
        let whitespace = Utils::is_ascii_ws(ch);
        match self.mode {
            Mode::Tag => {
                self.current.push(ch);
                if ch == '>' {
                    self.flush()?;
                    self.last_char_bytes = 0;
                    self.mode = Mode::Character;
                }
            }
            _ if ch == '<' => self.start(ch, Mode::Tag)?,
            Mode::Character | Mode::Whitespace if ch == '&' => self.start(ch, Mode::Entity)?,
            Mode::Whitespace if whitespace => self.current.push(ch),
            _ if whitespace => self.start(ch, Mode::Whitespace)?,
            Mode::Whitespace => self.start(ch, Mode::Character)?,
            Mode::Character => {
                if (self.current.is_empty() && Utils::is_word_char(ch))
                    || Utils::trailing_suffix_is_word(&self.current, previous_char_bytes)
                {
                    self.current.push(ch);
                } else {
                    self.start(ch, Mode::Character)?;
                }
            }
            Mode::Entity if ch == ';' => {
                if !self.current.is_empty() {
                    self.current.push(ch);
                }
                // The PHP check happens after pushing the entity, with a strict length > 2.
                if self.words.len() >= 2
                    && Utils::is_whitespace(&self.current)
                    && self.words.last().is_some_and(|last| Utils::is_whitespace(last))
                {
                    if let Some(mut space) = self.words.pop() {
                        space.push_str(&self.current);
                        self.current = space;
                    }
                    self.mode = Mode::Whitespace;
                } else {
                    self.flush()?;
                    self.last_char_bytes = 0;
                    self.mode = Mode::Character;
                }
            }
            Mode::Entity if Utils::is_word_char(ch) => self.current.push(ch),
            Mode::Entity => self.start(ch, Mode::Character)?,
        }
        Ok(())
    }
}

pub(crate) struct BlockExpression<'a> {
    original: &'a str,
    regex: Regex,
}

pub(crate) fn compile_expressions<'a, S: AsRef<str>>(
    expressions: &'a [S],
    limits: &Limits,
) -> Result<Vec<BlockExpression<'a>>, HtmlDiffError> {
    if expressions.len() > limits.max_block_expressions {
        return Err(HtmlDiffError::TooManyBlockExpressions {
            actual: expressions.len(),
            max: limits.max_block_expressions,
        });
    }
    expressions
        .iter()
        .map(|expression| {
            let original = expression.as_ref();
            let invalid = |message| HtmlDiffError::InvalidBlockExpression {
                expression: original.to_owned(),
                message,
            };
            let (body, flags) = slash_delimited(original);
            let mut builder = RegexBuilder::new(&body);
            for flag in flags.chars() {
                match flag {
                    'i' => builder.case_insensitive(true),
                    'm' => builder.multi_line(true),
                    's' => builder.dot_matches_new_line(true),
                    'u' => builder.unicode(true),
                    'x' => builder.ignore_whitespace(true),
                    _ => return Err(invalid(format!("unsupported flag {flag:?}"))),
                };
            }
            let regex = builder
                .size_limit(limits.regex_size_limit)
                .dfa_size_limit(limits.regex_dfa_size_limit)
                .build()
                .map_err(|error| invalid(error.to_string()))?;
            Ok(BlockExpression { original, regex })
        })
        .collect()
}

fn slash_delimited(expression: &str) -> (std::borrow::Cow<'_, str>, &str) {
    if let Some((end, _)) = expression.rmatch_indices('/').next()
        && expression.starts_with('/')
        && end != 0
    {
        let flags = &expression[end + 1..];
        let backslashes = expression.as_bytes()[..end]
            .iter()
            .rev()
            .take_while(|&&ch| ch == b'\\')
            .count();
        if backslashes.is_multiple_of(2) && flags.bytes().all(|byte| byte.is_ascii_alphabetic()) {
            let body = &expression[1..end];
            return (body.replace(r"\/", "/").into(), flags);
        }
    }
    (expression.into(), "")
}
