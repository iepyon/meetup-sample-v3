//! HTTP の共通の挙動（ルーティング・リクエストボディ・セキュリティヘッダ・ヘルスチェックと OpenAPI）
use crate::support::*;
use meetup_test_macros::describe;

fn post_login(content_type: &str, body: impl Into<Body>) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri("/auth/login")
        .header("content-type", content_type)
        .body(body.into())
        .expect("valid request")
}

fn get(uri: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .body(Body::empty())
        .expect("valid request")
}

describe!("HTTP の共通の挙動", {
    describe!("ルーティングと存在しないリソース", {
        test!(
            "未定義パスは 404、メソッド不一致は 405 の JSON",
            async {
                let case = TestCase::new().await;
                case.get_json("/nope")
                    .await
                    .assert_error(StatusCode::NOT_FOUND, "NOT_FOUND");
                case.delete("/health")
                    .await
                    .assert_error(StatusCode::METHOD_NOT_ALLOWED, "METHOD_NOT_ALLOWED");
            }
        );

        test!("存在しないリソースは 404", async {
            let case = TestCase::new().await;
            let user = case.create_user("nf-user").await;
            let ghost = "550e8400-e29b-41d4-a716-446655440000";
            for (method, path) in [
                ("GET", format!("/communities/{ghost}")),
                ("GET", format!("/communities/{ghost}/members")),
                ("POST", format!("/communities/{ghost}/members")),
            ] {
                let res = case.acting_as(&user).call(method, &path, None).await;
                assert_eq!(res.status(), StatusCode::NOT_FOUND, "{method} {path}");
                res.assert_json_path("code", "COMMUNITY_NOT_FOUND");
            }
        });

        test!("UUID でないパスは 400", async {
            let case = TestCase::new().await;
            case.get_json("/communities/abc")
                .await
                .assert_validation_error();
        });

        test!("デコードできないパスは 400 の BAD_REQUEST", async {
            let case = TestCase::new().await;
            case.get_json("/communities/%FF")
                .await
                .assert_error(StatusCode::BAD_REQUEST, "BAD_REQUEST");
        });

        test!(
            "ルートパラメータ名が検証エラーの文言に出る",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("pn-owner").await;
                let id = case.community("pn-comm").create(&owner).await;
                case.acting_as(&owner)
                    .patch(&format!("/communities/{id}/members/not-a-uuid/approve"))
                    .await
                    .assert_validation_error()
                    .assert_json_path(
                        "message",
                        "request/params/memberId must match format \"uuid\"",
                    );
            }
        );

        test!("メソッド不一致の 405 は Allow ヘッダ付き", async {
            let case = TestCase::new().await;
            let res = case.delete("/health").await;
            res.assert_status(StatusCode::METHOD_NOT_ALLOWED);
            assert!(res.headers().contains_key("allow"));
        });
    });

    describe!("リクエストボディ", {
        test!("壊れた JSON は 400 の INVALID_JSON になる", async {
            let case = TestCase::new().await;
            case.send(post_login("application/json", "{not json"))
                .await
                .assert_error(StatusCode::BAD_REQUEST, "INVALID_JSON");
        });

        test!("巨大なボディは 413 の JSON", async {
            let case = TestCase::new().await;
            let big = "x".repeat(200 * 1024);
            case.send(post_login(
                "application/json",
                format!("{{\"email\":\"{big}\"}}"),
            ))
            .await
            .assert_error(StatusCode::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE");
        });

        test!("JSON 以外のボディは 415 になる", async {
            let case = TestCase::new().await;
            case.send(post_login(
                "text/plain",
                r#"{"email":"a@example.com","password":"x"}"#,
            ))
            .await
            .assert_status(StatusCode::UNSUPPORTED_MEDIA_TYPE);
        });

        test!("charset 付きの JSON は受け付ける", async {
            let case = TestCase::new().await;
            case.send(post_login(
                "application/json; charset=utf-8",
                r#"{"email":"none@example.com","password":"x"}"#,
            ))
            .await
            .assert_unauthorized();
        });

        test!(
            "ボディのない POST は Content-Type なしでも受け付ける",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("nb-owner").await;
                let user = case.create_user("nb-user").await;
                let id = case.community("no-body").create(&owner).await;
                let req = Request::builder()
                    .method("POST")
                    .uri(format!("/communities/{id}/members"))
                    .header("authorization", format!("Bearer {}", user.token))
                    .body(Body::empty())
                    .expect("valid request");
                case.send(req).await.assert_created();
            }
        );
    });

    describe!("セキュリティヘッダ", {
        test!(
            "全応答にセキュリティヘッダが付き、JSON には CSP が付く",
            async {
                let case = TestCase::new().await;
                case.send(get("/health"))
                    .await
                    .assert_header("x-content-type-options", "nosniff")
                    .assert_header("x-frame-options", "DENY")
                    .assert_header("referrer-policy", "no-referrer")
                    .assert_header(
                        "content-security-policy",
                        "default-src 'none'; frame-ancestors 'none'",
                    );

                // /docs（Swagger UI の HTML）には CSP を付けない
                case.send(get("/docs"))
                    .await
                    .assert_header("x-content-type-options", "nosniff")
                    .assert_header_missing("content-security-policy");
            }
        );
    });

    describe!("ヘルスチェックと OpenAPI", {
        test!("ヘルスチェックと OpenAPI が返る", async {
            let case = TestCase::new().await;
            case.get_json("/health")
                .await
                .assert_ok()
                .assert_json_path("status", "ok");
            case.get_json("/openapi.json")
                .await
                .assert_ok()
                .assert_json_path("openapi", "3.0.3");
        });

        test!(
            "OpenAPI は全ルートを含み、/docs は SRI 付き HTML を返す",
            async {
                let case = TestCase::new().await;
                let doc = case.get_json("/openapi.json").await.json();
                for path in [
                    "/health",
                    "/auth/register",
                    "/auth/login",
                    "/auth/me",
                    "/communities",
                    "/communities/{id}",
                    "/communities/{id}/members",
                    "/communities/{id}/members/me",
                    "/communities/{id}/members/{memberId}",
                    "/communities/{id}/members/{memberId}/approve",
                    "/communities/{id}/members/{memberId}/reject",
                    "/communities/{id}/events",
                ] {
                    assert!(doc["paths"].get(path).is_some(), "{path} が OpenAPI に無い");
                }
                let res = case.send(get("/docs")).await;
                res.assert_ok();
                assert!(res.text().contains("integrity=\"sha384-"));
            }
        );
    });

    describe!("検証と認証の順序", {
        test!(
            "未認証でも不正なボディは 401 より先に 400 になる",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("ord-owner").await;
                let id = case.community("ord-comm").create(&owner).await;
                case.post_json("/communities", json!({ "name": "" }))
                    .await
                    .assert_validation_error();
                case.post_json(&format!("/communities/{id}/events"), json!({}))
                    .await
                    .assert_validation_error();
            }
        );

        test!(
            "未認証でも UUID でないパスは 401 より先に 400 になる",
            async {
                let case = TestCase::new().await;
                let ghost = "550e8400-e29b-41d4-a716-446655440000";
                case.patch(&format!("/communities/{ghost}/members/abc/approve"))
                    .await
                    .assert_validation_error();
            }
        );
    });
});
