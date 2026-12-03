//! 本番構成の SPA 配信（FRONTEND_DIST でビルド済み SPA を同一オリジン配信する構成）
use crate::support::*;
use meetup_backend::config::ThrottleConfig;
use meetup_test_macros::describe;

const HASHED_ASSET: &str = "app-0123456789abcdef.js";

/// ビルド済み SPA（index.html とハッシュ付きアセット）を一時ディレクトリに置き、同一オリジンで配信するアプリ
async fn spa_case() -> TestCase {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("meetup-spa-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create spa dir");
    std::fs::write(dir.join("index.html"), "<!doctype html><title>spa</title>")
        .expect("write index.html");
    std::fs::write(dir.join(HASHED_ASSET), "console.log(1)").expect("write asset");
    let dir = dir.to_string_lossy().into_owned();
    TestCase::build(|app| {
        app.with_throttle(ThrottleConfig::disabled())
            .with_frontend(Some(dir))
    })
    .await
}

describe!("本番構成の SPA 配信", {
    test!(
        "SPA のページ遷移は index.html を返し、セキュリティヘッダが付く",
        async {
            let case = spa_case().await;
            let res = case
                .request()
                .with_header("accept", "text/html")
                .get_json("/communities/0f8fad5b-d9cb-469f-a165-70867728950e")
                .await;
            res.assert_ok()
                .assert_header("cache-control", "no-cache")
                .assert_header("x-content-type-options", "nosniff")
                .assert_header_missing("content-security-policy");
            assert!(
                res.header("content-type")
                    .is_some_and(|v| v.starts_with("text/html")),
                "{:?}",
                res.headers()
            );
        }
    );

    test!(
        "SPA 構成でも JSON の API 呼び出しはそのまま通る",
        async {
            let case = spa_case().await;
            let res = case
                .request()
                .with_header("accept", "application/json")
                .get_json("/communities")
                .await;
            res.assert_ok();
            assert!(
                res.header("content-type")
                    .is_some_and(|v| v.starts_with("application/json")),
                "{:?}",
                res.headers()
            );
            assert!(res.headers().get("content-security-policy").is_some());
        }
    );

    test!(
        "ハッシュ付きの静的アセットは長期キャッシュされる",
        async {
            let case = spa_case().await;
            case.get_json(&format!("/{HASHED_ASSET}"))
                .await
                .assert_ok()
                .assert_header("cache-control", "public, max-age=31536000, immutable")
                .assert_header("x-content-type-options", "nosniff");
        }
    );
});
