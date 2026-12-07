// Ported from ssddanbrown/htmldiff v2.0.0 (src/Utils.php, b7bc848b, MIT License).

use std::borrow::Cow;
use std::sync::LazyLock;

use regex::Regex;

pub(crate) struct Utils;

const FORMATTING: [&str; 11] = [
    "strong", "b", "i", "em", "big", "small", "u", "sub", "sup", "strike", "s",
];

impl Utils {
    pub(crate) fn is_ascii_ws(ch: char) -> bool {
        matches!(ch, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c')
    }

    pub(crate) fn is_whitespace(mut text: &str) -> bool {
        if text.is_empty() {
            return false;
        }
        loop {
            text = text.trim_start_matches(Self::is_ascii_ws);
            if let Some(rest) = text.strip_prefix("&nbsp;") {
                text = rest;
            } else {
                return text.is_empty();
            }
        }
    }

    pub(crate) fn is_word(text: &str) -> bool {
        static WORD: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(r"[\p{L}\p{N}\p{Mn}\p{Pc}#@]")
                .unwrap_or_else(|error| panic!("constant word regex is invalid: {error}"))
        });
        WORD.is_match(text)
    }

    pub(crate) fn is_word_char(ch: char) -> bool {
        if ch.is_ascii() {
            ch.is_ascii_alphanumeric() || matches!(ch, '_' | '#' | '@')
        } else {
            Self::is_word(ch.encode_utf8(&mut [0; 4]))
        }
    }

    pub(crate) fn trailing_suffix_is_word(word: &str, last_char_bytes: usize) -> bool {
        let start = if last_char_bytes == 0 {
            0
        } else {
            word.len().saturating_sub(last_char_bytes)
        };
        word.get(start..).is_some_and(|suffix| {
            if let [byte] = suffix.as_bytes() {
                Self::is_word_char(char::from(*byte))
            } else {
                Self::is_word(suffix)
            }
        })
    }

    pub(crate) fn is_tag(item: &str) -> bool {
        !item.starts_with("<img")
            && item
                .trim_matches(Self::is_ascii_ws)
                .strip_prefix('<')
                .and_then(|tag| tag.strip_suffix('>'))
                .is_some_and(|body| !body.is_empty() && !body.contains('>'))
    }

    pub(crate) fn strip_any_attributes(word: &str) -> Cow<'_, str> {
        if !Self::is_tag(word) {
            return Cow::Borrowed(word);
        }
        let tag = word
            .match_indices('<')
            .find_map(|(i, _)| {
                let tail = &word[i + 1..];
                let end = tail
                    .find(|c| c == '>' || Self::is_ascii_ws(c))
                    .unwrap_or(tail.len());
                (end != 0).then(|| &word[i..i + 1 + end])
            })
            .unwrap_or("");
        let suffix = if word.ends_with("/>") && !tag.ends_with('/') {
            "/>"
        } else {
            ">"
        };
        if word.len() == tag.len() + suffix.len() && word.starts_with(tag) && word.ends_with(suffix) {
            Cow::Borrowed(word)
        } else {
            Cow::Owned([tag, suffix].concat())
        }
    }

    pub(crate) fn is_open_formatting(word: &str) -> bool {
        word.match_indices('<').any(|(i, _)| {
            let tail = &word[i + 1..];
            FORMATTING.iter().any(|name| {
                tail.get(..name.len())
                    .is_some_and(|head| head.eq_ignore_ascii_case(name))
                    && tail[name.len()..].starts_with(|ch| ch == '>' || Self::is_ascii_ws(ch))
            })
        })
    }

    pub(crate) fn is_close_formatting(word: &str) -> bool {
        word.strip_prefix("</")
            .and_then(|body| body.strip_suffix('>'))
            .is_some_and(|name| FORMATTING.iter().any(|tag| name.eq_ignore_ascii_case(tag)))
    }
}

#[cfg(test)]
mod tests {
    use super::Utils;

    #[test]
    fn tag_normalization_preserves_case_and_slash() {
        for (input, expected) in [
            ("<img src=x>", "<img src=x>"),
            ("<imgx src=x>", "<imgx src=x>"),
            ("<IMG src=x>", "<IMG>"),
            ("<p class=x>", "<p>"),
            ("</P>", "</P>"),
            ("<br />", "<br/>"),
            ("<br/>", "<br/>"),
            ("< >", ">"),
            ("< />", "/>"),
        ] {
            assert_eq!(Utils::strip_any_attributes(input), expected);
        }
    }

    #[test]
    fn suffix_must_be_utf8_and_zero_tests_the_entire_word() {
        assert!(!Utils::trailing_suffix_is_word("aé", 1));
        assert!(Utils::trailing_suffix_is_word("aé", 2));
        assert!(Utils::trailing_suffix_is_word("aé", 0));
        assert!(Utils::trailing_suffix_is_word("aé", 100));
        assert!(!Utils::trailing_suffix_is_word("", 0));
    }
}
