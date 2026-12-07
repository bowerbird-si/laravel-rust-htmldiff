//! Compare every case with the committed PHP 8.4 oracle output.

use std::{error::Error, fs, path::Path};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use laravel_rust_htmldiff_core::{Diff, HtmlDiffError, WordSplitter};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[test]
fn php_fixtures() -> Result<(), Box<dyn Error>> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../conformance");
    let mut groups = json_files(&root.join("cases"))?;
    groups.sort();
    let mut fixture_groups = json_files(&root.join("fixtures"))?;
    fixture_groups.sort();
    assert_eq!(groups, fixture_groups);
    assert!(!groups.is_empty());
    let mut failures = Vec::new();
    for group in groups {
        let cases: Value = serde_json::from_slice(&fs::read(root.join("cases").join(&group))?)?;
        let fixtures: Value = serde_json::from_slice(&fs::read(root.join("fixtures").join(&group))?)?;
        let provenance = &fixtures["generated_by"];
        assert!(required_str(&provenance["php"])?.starts_with("8.4."));
        assert_eq!(provenance["packages"]["ssddanbrown/htmldiff"], "v2.0.0");

        let cases = cases["cases"].as_array().ok_or("missing inputs")?;
        let fixtures = fixtures["cases"].as_array().ok_or("missing outputs")?;
        assert_eq!(cases.len(), fixtures.len(), "{group:?}");
        assert!(!cases.is_empty(), "{group:?}");
        for (case, fixture) in cases.iter().zip(fixtures) {
            assert_eq!(case["id"], fixture["id"], "{group:?}");
            let actual = evaluate(case).map_err(|error| format!("{}: {error}", case["id"]))?;
            // Intentional UTF-8 block divergence: record PHP's result without treating it as
            // the Rust contract, and assert both sides so a changed oracle is still noticed.
            if let Some(expected_rust) = case.get("rust_out") {
                assert_eq!(
                    case["php_out"], fixture["out"],
                    "recorded divergence changed for {}",
                    case["id"]
                );
                if actual != *expected_rust {
                    failures.push(format!("{}: expected {expected_rust}, got {actual}", case["id"]));
                }
            } else if actual != fixture["out"] {
                failures.push(format!(
                    "{}: expected {}, got {actual}",
                    case["id"], fixture["out"]
                ));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    Ok(())
}

fn json_files(dir: &Path) -> Result<Vec<std::ffi::OsString>, Box<dyn Error>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if entry.path().extension().is_some_and(|ext| ext == "json") {
            files.push(entry.file_name());
        }
    }
    Ok(files)
}

fn required_str(value: &Value) -> Result<&str, Box<dyn Error>> {
    value.as_str().ok_or_else(|| "expected a JSON string".into())
}

fn evaluate(case: &Value) -> Result<Value, Box<dyn Error>> {
    let patterns = case["block_expressions"]
        .as_array()
        .into_iter()
        .flatten()
        .map(required_str)
        .collect::<Result<Vec<_>, _>>()?;
    let result = match required_str(&case["fn"])? {
        "diff.execute" if case["large_attribute"] == true => {
            let payload = STANDARD.encode("cattestingstring".repeat(10_000));
            let old = format!(r#"<p data-test="{payload}">contnent</p>"#);
            let new = format!(r#"<p data-test="{payload}cat">contnent2</p>"#);
            Diff::execute(&old, &new).map(|html| json!(format!("{:x}", Sha256::digest(html))))
        }
        "diff.execute" => {
            Diff::execute(required_str(&case["old"])?, required_str(&case["new"])?).map(Value::String)
        }
        "diff.build" => {
            let mut diff = Diff::new(required_str(&case["old"])?, required_str(&case["new"])?);
            if let Some(value) = case["repeating_words_accuracy"].as_f64() {
                diff.repeating_words_accuracy(value);
            }
            if let Some(value) = case["ignore_whitespace_differences"].as_bool() {
                diff.ignore_whitespace_differences(value);
            }
            if let Some(value) = case["orphan_match_threshold"].as_f64() {
                diff.orphan_match_threshold(value);
            }
            for pattern in patterns {
                diff.add_block_expression(pattern);
            }
            diff.build().map(Value::String)
        }
        "word_splitter.split" => {
            WordSplitter::convert_html_to_list_of_words(required_str(&case["text"])?, &patterns)
                .map(|words| json!(words))
        }
        other => return Err(format!("unknown fixture function: {other}").into()),
    };
    match result {
        Err(HtmlDiffError::OverlappingBlockExpression { expression, offset }) => {
            if let Some(expected) = case["overlap_offset"].as_u64() {
                assert_eq!(offset as u64, expected, "{}", case["id"]);
            }
            Ok(json!({ "error": "overlapping_block_expression", "expression": expression }))
        }
        other => Ok(other?),
    }
}
