#![no_main]

use laravel_rust_htmldiff_core::{Limits, WordSplitter};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 32 * 1024 {
        return;
    }
    let text = String::from_utf8_lossy(data);
    let limits = Limits::new()
        .with_max_input_bytes(32 * 1024)
        .with_max_tokens(8_192);

    let _ = WordSplitter::convert_html_to_list_of_words_with_limits(&text, &[], &limits);
    let _ = WordSplitter::convert_html_to_list_of_words_with_limits(
        &text,
        &[r"/[\d]{1,2}[\s]*(Jan|Feb)[\s]*[\d]{4}/"],
        &limits,
    );
});
