// Ported from ssddanbrown/htmldiff v2.0.0 (src/MatchFinder.php, b7bc848b, MIT License).
// Ported from ssddanbrown/htmldiff v2.0.0 (src/DiffMatch.php, b7bc848b, MIT License).
// Ported from ssddanbrown/htmldiff v2.0.0 (src/MatchOptions.php, b7bc848b, MIT License).

use std::{borrow::Cow, collections::HashMap, mem, ops::Range};

use crate::{HtmlDiffError, utils::Utils};

#[derive(Clone, Copy, Debug)]
pub(crate) struct MatchOptions {
    pub(crate) repeating_words_accuracy: f64,
    pub(crate) ignore_whitespace_differences: bool,
}

#[derive(Clone, Copy, Default)]
pub(crate) struct DiffMatch {
    pub(crate) old: usize,
    pub(crate) new: usize,
    pub(crate) size: usize,
}

impl DiffMatch {
    pub(crate) fn end_old(self) -> usize {
        self.old + self.size
    }

    pub(crate) fn end_new(self) -> usize {
        self.new + self.size
    }

    fn touches(self, next: Self) -> bool {
        self.end_old() == next.old && self.end_new() == next.new
    }
}

pub(crate) struct MatchFinder<'a> {
    old: Vec<Cow<'a, str>>,
    new: Vec<Cow<'a, str>>,
    prune_threshold: f64,
    granularity: usize,
    budget: WorkBudget,
}

struct WorkBudget {
    used: usize,
    max: usize,
}

impl WorkBudget {
    fn charge(&mut self) -> Result<(), HtmlDiffError> {
        if self.used == self.max {
            return Err(HtmlDiffError::WorkBudgetExceeded { max: self.max });
        }
        self.used += 1;
        Ok(())
    }
}

enum Search {
    Window(Range<usize>, Range<usize>),
    Emit(DiffMatch),
}

impl<'a> MatchFinder<'a> {
    pub(crate) fn new(old: &'a [String], new: &'a [String], options: MatchOptions, max: usize) -> Self {
        let normalize = |words: &'a [String]| {
            words
                .iter()
                .map(|word| {
                    let key = Utils::strip_any_attributes(word);
                    if options.ignore_whitespace_differences && Utils::is_whitespace(&key) {
                        Cow::Borrowed(" ")
                    } else {
                        key
                    }
                })
                .collect()
        };
        Self {
            old: normalize(old),
            new: normalize(new),
            granularity: 4.min(old.len().min(new.len())),
            prune_threshold: new.len() as f64 * options.repeating_words_accuracy,
            budget: WorkBudget { used: 0, max },
        }
    }

    pub(crate) fn find_matching_blocks(mut self) -> Result<Vec<DiffMatch>, HtmlDiffError> {
        let mut matches = Vec::new();
        let mut stack = vec![Search::Window(0..self.old.len(), 0..self.new.len())];
        while let Some(task) = stack.pop() {
            match task {
                Search::Emit(found) => matches.push(found),
                Search::Window(old, new) => {
                    let Some(found) = self.find_match(old.clone(), new.clone())? else {
                        continue;
                    };
                    if found.end_old() < old.end && found.end_new() < new.end {
                        stack.push(Search::Window(found.end_old()..old.end, found.end_new()..new.end));
                    }
                    // Push right, then the match, then left to reproduce PHP's in-order traversal.
                    stack.push(Search::Emit(found));
                    if old.start < found.old && new.start < found.new {
                        stack.push(Search::Window(old.start..found.old, new.start..found.new));
                    }
                }
            }
        }
        Ok(matches)
    }

    fn find_match(
        &mut self,
        old: Range<usize>,
        new: Range<usize>,
    ) -> Result<Option<DiffMatch>, HtmlDiffError> {
        if self.prune_threshold < 1.0 {
            return Ok(None);
        }
        for g in (1..=self.granularity.min(old.len()).min(new.len())).rev() {
            let mut word_indices = HashMap::<String, Vec<usize>>::new();
            for (start, window) in self.new[new.clone()].windows(g).enumerate() {
                let end = new.start + start + g - 1;
                word_indices.entry(window.concat()).or_default().push(end);
            }
            word_indices.retain(|_, positions| positions.len() as f64 <= self.prune_threshold);
            if word_indices.is_empty() {
                continue;
            }

            let mut previous = Vec::<(usize, usize)>::new();
            let mut current = Vec::new();
            let mut best = None;
            let mut best_run = 0;
            let mut key = String::new();
            for (start, window) in self.old[old.clone()].windows(g).enumerate() {
                let end = old.start + start + g - 1;
                key.clear();
                for word in window {
                    key.push_str(word);
                }
                current.clear();
                if let Some(positions) = word_indices.get(&key) {
                    // Both rows are ordered by position. Visit each predecessor at most once.
                    let mut preceding = previous.iter().peekable();
                    for &position in positions {
                        self.budget.charge()?;
                        let run = position.checked_sub(1).map_or(1, |target| {
                            while preceding.next_if(|&&(offset, _)| offset < target).is_some() {}
                            preceding
                                .next_if(|&&(offset, _)| offset == target)
                                .map_or(1, |&(_, len)| len + 1)
                        });
                        current.push((position, run));
                        if run > best_run {
                            best_run = run;
                            let size = run + g - 1;
                            best = Some(DiffMatch {
                                old: end + 1 - size,
                                new: position + 1 - size,
                                size,
                            });
                        }
                    }
                }
                mem::swap(&mut previous, &mut current);
            }
            if best.is_some() {
                return Ok(best);
            }
        }
        Ok(None)
    }
}

pub(crate) fn remove_orphans<'a>(
    old: &'a [String],
    new: &'a [String],
    mut matches: Vec<DiffMatch>,
    threshold: f64,
) -> impl Iterator<Item = DiffMatch> + 'a {
    matches.push(DiffMatch {
        old: old.len(),
        new: new.len(),
        size: 0,
    });
    let mut previous = DiffMatch::default();
    let mut matches = matches.into_iter().peekable();
    std::iter::from_fn(move || {
        while let Some(current) = matches.next() {
            // Peek after consuming current, to retain the sentinel unconditionally.
            let keep = matches.peek().is_none_or(|&next| {
                if previous.touches(current) || current.touches(next) || threshold == 0.0 {
                    return true;
                }
                let length = |tokens: &[String]| tokens.iter().map(|w| w.chars().count()).sum::<usize>();
                let old_distance = length(&old[previous.end_old()..next.old]);
                let new_distance = length(&new[previous.end_new()..next.new]);
                let match_length = length(&new[current.new..current.end_new()]);
                match_length as f64 > old_distance.max(new_distance) as f64 * threshold
            });
            // PHP advances previous whether or not it emitted the current match.
            previous = current;
            if keep {
                return Some(current);
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::{MatchFinder, MatchOptions, remove_orphans};
    use crate::{Diff, WordSplitter, render::render};

    #[test]
    fn four_token_windows_match_spaces_pruned_at_granularity_one() -> Result<(), Box<dyn std::error::Error>> {
        let cases: Value = serde_json::from_str(include_str!("../../../conformance/cases/options.json"))?;
        let case = cases["cases"]
            .as_array()
            .ok_or("missing options cases")?
            .iter()
            .find(|case| case["id"] == "granularity-four-keeps-whitespace")
            .ok_or("missing granularity fixture")?;
        let old_html = case["old"].as_str().ok_or("missing old HTML")?;
        let new_html = case["new"].as_str().ok_or("missing new HTML")?;
        let accuracy = case["repeating_words_accuracy"]
            .as_f64()
            .ok_or("missing accuracy")?;
        let old = WordSplitter::convert_html_to_list_of_words(old_html, &[])?;
        let new = WordSplitter::convert_html_to_list_of_words(new_html, &[])?;
        let mut finder = MatchFinder::new(
            &old,
            &new,
            MatchOptions {
                repeating_words_accuracy: accuracy,
                ignore_whitespace_differences: true,
            },
            usize::MAX,
        );
        assert_eq!(finder.granularity, 4);
        let full = Diff::new(old_html, new_html)
            .repeating_words_accuracy(accuracy)
            .build()?;
        // At granularity one, three spaces exceed the 2.5 occurrence threshold
        // and the first A starts a match before the four-token window.
        finder.granularity = 1;
        let one = render(
            &old,
            &new,
            remove_orphans(&old, &new, finder.find_matching_blocks()?, 0.0),
        );
        assert_eq!(
            full,
            r#"<del class="diffdel">A X B Z</del> A B <del class="diffdel">Q</del>"#
        );
        assert_ne!(one, full);
        Ok(())
    }
}
