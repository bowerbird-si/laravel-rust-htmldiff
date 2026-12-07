//! Verify configuration and singleton identity with the real Laravel container.

use std::sync::Arc;

use laravel::Application;
use laravel_rust_htmldiff::{HtmlDiff, HtmlDiffConfig, HtmlDiffError, HtmlDiffServiceProvider};

#[tokio::test]
async fn provider_respects_config_and_shares_service() -> Result<(), HtmlDiffError> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(HtmlDiffServiceProvider);
        })
        .with_config(|config, _| {
            config.set(HtmlDiffConfig::new().with_ignore_whitespace_differences(false));
        })
        .create();
    let service: Arc<HtmlDiff> = app.resolve::<HtmlDiff>().await.into();
    let again: Arc<HtmlDiff> = app.resolve::<HtmlDiff>().await.into();

    assert!(!service.config().ignore_whitespace_differences());
    assert_eq!(
        service.diff("tom jerry", "tom&nbsp;jerry")?,
        r#"tom<del class="diffmod">&nbsp;</del><ins class="diffmod">&nbsp;</ins>jerry"#
    );
    assert!(Arc::ptr_eq(&service, &again));
    Ok(())
}

#[tokio::test]
async fn provider_seeds_default_config() -> Result<(), HtmlDiffError> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(HtmlDiffServiceProvider);
        })
        .create();
    let service = app.resolve::<HtmlDiff>().await;
    assert_eq!(service.config(), &HtmlDiffConfig::default());
    assert_eq!(service.diff("tom jerry", "tom&nbsp;jerry")?, "tom&nbsp;jerry");
    Ok(())
}

#[test]
fn config_rejects_oversized_block_expression_without_copying() {
    let oversized = "a".repeat(4 * 1024 + 1);
    let config = HtmlDiffConfig::new().with_block_expression(oversized);
    assert_eq!(
        config.diff("", ""),
        Err(HtmlDiffError::BlockExpressionTooLong {
            actual: 4 * 1024 + 1,
            max: 4 * 1024,
        })
    );
}
