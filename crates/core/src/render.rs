// Ported from ssddanbrown/htmldiff v2.0.0 (src/Diff.php, b7bc848b, MIT License).
// Ported from ssddanbrown/htmldiff v2.0.0 (src/Action.php, b7bc848b, MIT License).
// Ported from ssddanbrown/htmldiff v2.0.0 (src/Operation.php, b7bc848b, MIT License).

use crate::{matching::DiffMatch, utils::Utils};

pub(crate) enum Action {
    Equal,
    Delete,
    Insert,
    Replace,
}

pub(crate) struct Operation<'a> {
    action: Action,
    old: &'a [String],
    new: &'a [String],
}

pub(crate) fn render(old: &[String], new: &[String], matches: impl Iterator<Item = DiffMatch>) -> String {
    let mut renderer = Renderer {
        out: String::new(),
        formatting: Vec::new(),
    };
    let (mut old_pos, mut new_pos) = (0, 0);
    for found in matches {
        let action = match (old_pos != found.old, new_pos != found.new) {
            (false, false) => None,
            (true, false) => Some(Action::Delete),
            (false, true) => Some(Action::Insert),
            (true, true) => Some(Action::Replace),
        };
        if let Some(action) = action {
            renderer.perform(Operation {
                action,
                old: &old[old_pos..found.old],
                new: &new[new_pos..found.new],
            });
        }
        old_pos = found.end_old();
        new_pos = found.end_new();
        renderer.perform(Operation {
            action: Action::Equal,
            old: &[],
            new: &new[found.new..new_pos],
        });
    }
    renderer.out
}

struct Renderer<'a> {
    out: String,
    formatting: Vec<&'a str>,
}

impl<'a> Renderer<'a> {
    fn perform(&mut self, operation: Operation<'a>) {
        match operation.action {
            Action::Equal => self.out.extend(operation.new.iter().map(String::as_str)),
            Action::Delete => self.insert_tag("del", "diffdel", operation.old),
            Action::Insert => self.insert_tag("ins", "diffins", operation.new),
            Action::Replace => {
                self.insert_tag("del", "diffmod", operation.old);
                self.insert_tag("ins", "diffmod", operation.new);
            }
        }
    }

    fn insert_tag(&mut self, tag: &str, class: &str, mut words: &'a [String]) {
        while let Some(first) = words.first() {
            let non_tags = run_length(words, |word| !Utils::is_tag(word));
            let (mut before, mut after) = ("", "");
            if non_tags != 0 {
                self.out.extend(["<", tag, " class=\"", class, "\">"]);
                for (i, word) in words[..non_tags].iter().enumerate() {
                    self.out
                        .push_str(if i == 0 && word == " " { "&nbsp;" } else { word });
                }
                self.out.extend(["</", tag, ">"]);
                words = &words[non_tags..];
            } else if Utils::is_open_formatting(first) {
                self.formatting.push(first);
                after = "<ins class=\"mod\">";
                if tag == "del" {
                    words = &words[run_length(words, Utils::is_open_formatting)..];
                }
            } else if Utils::is_close_formatting(first) {
                if let Some(open) = self.formatting.pop()
                    && words
                        .last()
                        .is_some_and(|last| last.bytes().filter(|&b| b != b'/').eq(open.bytes()))
                {
                    before = "</ins>";
                }
                if tag == "del" {
                    words = &words[run_length(words, Utils::is_close_formatting)..];
                }
            }
            let tags = run_length(words, Utils::is_tag);
            self.out.push_str(before);
            self.out.extend(words[..tags].iter().map(String::as_str));
            self.out.push_str(after);
            words = &words[tags..];
        }
    }
}

fn run_length(words: &[String], condition: impl Fn(&str) -> bool) -> usize {
    words.iter().take_while(|word| condition(word)).count()
}
