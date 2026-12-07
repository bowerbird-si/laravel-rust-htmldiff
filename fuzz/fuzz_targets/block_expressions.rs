#![no_main]

use laravel_rust_htmldiff_core::{Diff, Limits};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 8 * 1024 {
        return;
    }
    let text = String::from_utf8_lossy(data);
    let mut parts = text.splitn(3, '\0');
    let pattern = parts.next().unwrap_or_default();
    let old_html = parts.next().unwrap_or_default();
    let new_html = parts.next().unwrap_or_default();

    let limits = Limits::new()
        .with_max_input_bytes(8 * 1024)
        .with_max_tokens(2_048)
        .with_max_block_expressions(4)
        .with_regex_size_limit(128 * 1024)
        .with_regex_dfa_size_limit(128 * 1024)
        .with_max_match_comparisons(100_000);

    let mut diff = Diff::new(old_html, new_html);
    diff.add_block_expression(pattern).limits(limits);
    let _ = diff.build();
});
