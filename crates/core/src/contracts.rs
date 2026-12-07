//! Rust-specific API and resource contracts.

use crate::{Diff, HtmlDiffError, Limits, WordSplitter};

#[test]
fn build_is_reusable() -> Result<(), HtmlDiffError> {
    let mut diff = Diff::new("x 1 Jan 2026", "x 2 Jan 2026");
    diff.add_block_expression(r"/\d+ Jan \d+/");
    let expected = r#"x<del class="diffmod"> 1 Jan 2026</del><ins class="diffmod"> 2 Jan 2026</ins>"#;
    assert_eq!(diff.build()?, expected);
    assert_eq!(diff.build()?, expected);
    assert_eq!(diff.clone().build()?, expected);
    Ok(())
}

#[test]
fn validates_options_and_limits_in_order_even_on_equal_inputs() -> Result<(), HtmlDiffError> {
    let mut diff = Diff::new("é", "é");
    diff.limits(
        Limits::new()
            .with_max_input_bytes(1)
            .with_max_block_expressions(0),
    )
    .add_block_expression("[")
    .orphan_match_threshold(2.0);
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.01, 1.01] {
        assert!(matches!(
            diff.repeating_words_accuracy(invalid).build(),
            Err(HtmlDiffError::InvalidOption {
                name: "repeating_words_accuracy",
                ..
            })
        ));
    }
    assert!(matches!(
        diff.repeating_words_accuracy(1.0).build(),
        Err(HtmlDiffError::InvalidOption {
            name: "orphan_match_threshold",
            ..
        })
    ));
    assert_eq!(
        diff.orphan_match_threshold(0.0).build(),
        Err(HtmlDiffError::TooManyBlockExpressions { actual: 1, max: 0 })
    );
    let limits = Limits::new().with_max_input_bytes(1).with_max_tokens(0);
    assert!(matches!(
        diff.limits(limits.clone()).build(),
        Err(HtmlDiffError::InvalidBlockExpression { .. })
    ));
    assert_eq!(
        Diff::new("é", "é").limits(limits.clone()).build(),
        Err(HtmlDiffError::InputTooLarge {
            side: "old",
            actual: 2,
            max: 1
        })
    );
    assert_eq!(
        Diff::new("a", "é").limits(limits.clone()).build(),
        Err(HtmlDiffError::InputTooLarge {
            side: "new",
            actual: 2,
            max: 1
        })
    );
    assert_eq!(Diff::new("a", "a").limits(limits).build()?, "a");
    assert_eq!(
        Diff::new("a", "a")
            .add_block_expression("a")
            .add_block_expression("[a]")
            .limits(Limits::new().with_max_match_comparisons(0))
            .build()?,
        "a"
    );
    Ok(())
}

#[test]
fn enforces_token_limits_in_input_order() -> Result<(), HtmlDiffError> {
    let limits = Limits::new().with_max_tokens(2);
    assert_eq!(
        WordSplitter::convert_html_to_list_of_words_with_limits("x &nbsp;", &[], &limits)?,
        ["x", " &nbsp;"]
    );
    assert_eq!(
        WordSplitter::convert_html_to_list_of_words_with_limits("a b", &[], &limits),
        Err(HtmlDiffError::TooManyTokens {
            side: "text",
            actual: 3,
            max: 2
        })
    );
    assert_eq!(
        Diff::new("a b", "a c").limits(limits.clone()).build(),
        Err(HtmlDiffError::TooManyTokens {
            side: "old",
            actual: 3,
            max: 2
        })
    );
    assert_eq!(
        Diff::new("a", "a c").limits(limits).build(),
        Err(HtmlDiffError::TooManyTokens {
            side: "new",
            actual: 3,
            max: 2
        })
    );
    Ok(())
}

#[test]
fn bounds_match_work_per_build() -> Result<(), HtmlDiffError> {
    let repetitive = "repeat ".repeat(1_000);
    let old = format!("{repetitive}left");
    let new = format!("{repetitive}right");
    let mut diff = Diff::new(&old, &new);
    diff.limits(Limits::new().with_max_match_comparisons(100));
    assert_eq!(diff.build(), Err(HtmlDiffError::WorkBudgetExceeded { max: 100 }));
    diff.repeating_words_accuracy(0.0);
    assert!(diff.build()?.contains(r#"<del class="diffmod">repeat"#));

    let mut diff = Diff::new("a", "a b");
    diff.limits(Limits::new().with_max_match_comparisons(1));
    assert_eq!(diff.build()?, r#"a<ins class="diffins">&nbsp;b</ins>"#);
    assert_eq!(diff.build()?, r#"a<ins class="diffins">&nbsp;b</ins>"#);

    // Matches split the remaining windows. Both passes share the same budget.
    let mut diff = Diff::new("a<old>b", "a<new>b");
    assert_eq!(
        diff.limits(Limits::unlimited().with_max_match_comparisons(2))
            .build(),
        Err(HtmlDiffError::WorkBudgetExceeded { max: 2 })
    );
    assert_eq!(diff.limits(Limits::unlimited()).build()?, "a<old><new>b");
    Ok(())
}

#[test]
fn block_spans_use_utf8_boundaries_and_skip_empty_matches() -> Result<(), HtmlDiffError> {
    let split = WordSplitter::convert_html_to_list_of_words;
    assert_eq!(split("a b", &["^"])?, ["a", " ", "b"]);
    assert_eq!(split("a été b", &["été"])?, ["a", " été", " ", "b"]);
    assert_eq!(split("aéx", &["/aé/u"])?, ["aé", "x"]);
    assert_eq!(
        split("a été", &["été", "é"]),
        Err(HtmlDiffError::OverlappingBlockExpression {
            expression: "é".into(),
            offset: 2
        })
    );
    Ok(())
}

#[test]
fn recognizes_only_slash_delimiters_and_supported_flags() -> Result<(), HtmlDiffError> {
    let split = WordSplitter::convert_html_to_list_of_words;
    assert_eq!(split("a #abc# x", &["#abc#"])?, ["a", " #abc#", " ", "x"]);
    assert_eq!(
        split("a ABC/def z", &[r"/abc\/def/i"])?,
        ["a", " ABC/def", " ", "z"]
    );
    assert_eq!(split("a A\nB z", &["/a . b/isx"])?, ["a", " A\nB", " ", "z"]);
    assert_eq!(split("a\nB C", &["/^b c/im"])?, ["a", "\nB C"]);
    assert_eq!(split("a /z/2 x", &["/z/2"])?, ["a", " /z/2", " ", "x"]);
    assert_eq!(split("a \\ z", &[r"/\\/"])?, ["a", " \\", " ", "z"]);
    assert_eq!(split("a /a/ z", &[r"/a\/"])?, ["a", " /a/", " ", "z"]);

    for invalid in ["/x/A", "(?=x)", r"(x)\1"] {
        assert!(matches!(split("x", &[invalid]),
            Err(HtmlDiffError::InvalidBlockExpression { expression, .. }) if expression == invalid));
    }
    Ok(())
}

#[test]
fn rejects_oversized_raw_block_expressions_before_parsing() -> Result<(), HtmlDiffError> {
    let default_max = 4 * 1024;
    assert_eq!(Limits::default().max_block_expression_bytes(), default_max);
    let at_limit = format!("/{}/i", "a".repeat(default_max - 3));
    assert_eq!(
        WordSplitter::convert_html_to_list_of_words("", &[&at_limit])?,
        Vec::<String>::new()
    );

    // The full raw expression is counted, including delimiters and the unsupported flag.
    let over_limit = format!("/{}/Q", "a".repeat(default_max - 2));
    assert_eq!(
        WordSplitter::convert_html_to_list_of_words("", &[&over_limit]),
        Err(HtmlDiffError::BlockExpressionTooLong {
            actual: default_max + 1,
            max: default_max
        })
    );
    assert_eq!(
        Diff::new("", "").add_block_expression(over_limit).build(),
        Err(HtmlDiffError::BlockExpressionTooLong {
            actual: default_max + 1,
            max: default_max
        })
    );

    let limits = Limits::new().with_max_block_expression_bytes(4);
    assert_eq!(limits.max_block_expression_bytes(), 4);
    assert_eq!(
        Diff::new("", "")
            .limits(limits.clone())
            .add_block_expression("/é/")
            .build()?,
        ""
    );
    assert_eq!(
        Diff::new("", "")
            .limits(limits)
            .add_block_expression("/é/i")
            .build(),
        Err(HtmlDiffError::BlockExpressionTooLong { actual: 5, max: 4 })
    );
    assert_eq!(Limits::unlimited().max_block_expression_bytes(), usize::MAX);
    Ok(())
}

#[test]
fn joins_fifty_thousand_nbsp_segments_without_rescanning() -> Result<(), HtmlDiffError> {
    let whitespace = " &nbsp;".repeat(50_000);
    let input = format!("x{whitespace}end");
    let start = std::time::Instant::now();
    let words = WordSplitter::convert_html_to_list_of_words(&input, &[])?;
    let elapsed = start.elapsed();
    assert_eq!(words, ["x", whitespace.as_str(), "end"]);
    assert!(
        elapsed < std::time::Duration::from_secs(1),
        "split took {elapsed:?}"
    );
    Ok(())
}

#[test]
fn configures_regex_limits() -> Result<(), HtmlDiffError> {
    let strict = Limits::new()
        .with_regex_size_limit(1)
        .with_regex_dfa_size_limit(0);
    assert_eq!(strict.regex_size_limit(), 1);
    assert_eq!(strict.regex_dfa_size_limit(), 0);
    assert!(matches!(
        WordSplitter::convert_html_to_list_of_words_with_limits("x", &["[a-z]{500}"], &strict),
        Err(HtmlDiffError::InvalidBlockExpression { .. })
    ));
    let no_cache = Limits::new().with_regex_dfa_size_limit(0);
    assert_eq!(
        WordSplitter::convert_html_to_list_of_words_with_limits("a x y b", &["x y"], &no_cache)?,
        ["a", " x y", " ", "b"]
    );
    Ok(())
}

#[test]
fn diffs_large_attributes_without_matching_them_as_text() -> Result<(), HtmlDiffError> {
    let attribute = "cat".repeat(65_536);
    let old = format!(r#"<p data-test="{attribute}">draft</p>"#);
    let new = format!(r#"<p data-test="{attribute}x">final</p>"#);
    let result = Diff::new(&old, &new)
        .limits(Limits::new().with_max_match_comparisons(3))
        .build()?;
    assert_eq!(
        result,
        format!(
            r#"<p data-test="{attribute}x"><del class="diffmod">draft</del><ins class="diffmod">final</ins></p>"#
        )
    );
    Ok(())
}
