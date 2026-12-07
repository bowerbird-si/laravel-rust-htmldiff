#![no_main]

use laravel_rust_htmldiff_core::{Diff, Limits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 32 * 1024 {
        return;
    }
    let text = String::from_utf8_lossy(data);
    let mid = text.floor_char_boundary(text.len() / 2);
    let (old_html, new_html) = text.split_at(mid);

    let limits = Limits::new()
        .with_max_input_bytes(32 * 1024)
        .with_max_tokens(8_192)
        .with_max_match_comparisons(200_000);

    let mut default_diff = Diff::new(old_html, new_html);
    default_diff.limits(limits.clone());
    let _ = default_diff.build();

    let mut strict_diff = Diff::new(old_html, new_html);
    strict_diff
        .ignore_whitespace_differences(false)
        .repeating_words_accuracy(0.5)
        .orphan_match_threshold(0.2)
        .limits(limits);
    let _ = strict_diff.build();
});
