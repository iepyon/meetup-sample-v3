//! レート制限と Cache-Control
use crate::support::*;
use meetup_test_macros::describe;

describe!("レート制限とキャッシュ", {
    describe!("レート制限", {
        test!("レート制限を有効にすると上限超過で 429", async {
            let case = TestCase::build(|app| app).await;
            let mut last = StatusCode::OK;
            for _ in 0..61 {
                last = case.get_json("/communities").await.status();
            }
            assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
        });

        test!("429 では keep-alive をやめて接続を閉じる", async {
            let case = TestCase::build(|app| app).await;
            for _ in 0..60 {
                case.get_json("/communities").await;
            }
            case.get_json("/communities")
                .await
                .assert_error(StatusCode::TOO_MANY_REQUESTS, "TOO_MANY_REQUESTS")
                .assert_header("connection", "close")
                .assert_header("x-content-type-options", "nosniff");
        });

        test!("ログインは短時間に繰り返すと 429 になる", async {
            let case = TestCase::build(|app| app).await;
            let mut last = StatusCode::OK;
            for _ in 0..21 {
                last = case
                    .post_json(
                        "/auth/login",
                        json!({ "email": "a@example.com", "password": "x" }),
                    )
                    .await
                    .status();
            }
            assert_eq!(last, StatusCode::TOO_MANY_REQUESTS);
        });
    });

    describe!("キャッシュ", {
        test!("キャッシュヘッダは公開 GET のみ public", async {
            let case = TestCase::new().await;
            let owner = case.create_user("cache").await;
            let public = case.get_json("/communities").await;
            assert!(
                public
                    .header("cache-control")
                    .is_some_and(|v| v.starts_with("public")),
                "{:?}",
                public.headers()
            );
            case.acting_as(&owner)
                .get_json("/communities")
                .await
                .assert_header("cache-control", "private, no-store");
        });

        test!(
            "公開 GET でもエラー応答は共有キャッシュに載せない",
            async {
                let case = TestCase::new().await;
                case.get_json("/communities/00000000-0000-4000-8000-000000000000")
                    .await
                    .assert_not_found()
                    .assert_header("cache-control", "private, no-store")
                    .assert_header("vary", "Authorization, Accept");
            }
        );
    });
});
