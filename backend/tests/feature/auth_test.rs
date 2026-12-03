//! 認証（新規登録・ログイン・トークン）
use crate::support::*;
use meetup_test_macros::describe;

describe!("認証", {
    describe!("新規登録", {
        test!(
            "登録するとトークンとアカウントが返りパスワードハッシュは含まれない",
            async {
                let case = TestCase::new().await;
                let res = case
                    .post_json(
                        "/auth/register",
                        json!({ "name": "太郎", "email": "taro@example.com", "password": "secret-pass" }),
                    )
                    .await;
                res.assert_created()
                    .assert_json_path("account.email", "taro@example.com")
                    .assert_json_missing("account.passwordHash");
                assert!(res.json_path("token").is_string());
            }
        );

        test!("同じメールアドレスの登録は 409 になる", async {
            let case = TestCase::new().await;
            case.create_user("dup").await;
            case.post_json(
                "/auth/register",
                json!({ "name": "x", "email": "dup@example.com", "password": "password1" }),
            )
            .await
            .assert_error(StatusCode::CONFLICT, "DUPLICATE_EMAIL");
        });

        test!("不正な入力は 400 の VALIDATION_ERROR になる", async {
            let case = TestCase::new().await;
            case.post_json(
                "/auth/register",
                json!({ "name": "", "email": "bad", "password": "p" }),
            )
            .await
            .assert_validation_error();
        });

        test!("長すぎるパスワードは 400", async {
            let case = TestCase::new().await;
            case.post_json(
                "/auth/register",
                json!({ "name": "n", "email": "long@example.com", "password": "a".repeat(73) }),
            )
            .await
            .assert_validation_error();
        });

        test!(
            "メールアドレスは大文字小文字を区別せず登録とログインができる",
            async {
                let case = TestCase::new().await;
                case.post_json(
                    "/auth/register",
                    json!({ "name": "case", "email": "Case.User@Example.com", "password": "pass1234" }),
                )
                .await
                .assert_created();

                let dup = case
                    .post_json(
                        "/auth/register",
                        json!({ "name": "case2", "email": "case.user@example.com", "password": "pass1234" }),
                    )
                    .await;
                dup.assert_status(StatusCode::CONFLICT);
                assert!(
                    !dup.string("message").contains('@'),
                    "応答にメールアドレスを含めない"
                );

                case.post_json(
                    "/auth/login",
                    json!({ "email": "CASE.USER@example.com", "password": "pass1234" }),
                )
                .await
                .assert_ok();
            }
        );

        test!(
            "新規登録のパスワードが 8 文字未満なら 400",
            async {
                let case = TestCase::new().await;
                case.post_json(
                    "/auth/register",
                    json!({ "name": "short", "email": "short@example.com", "password": "1234567" }),
                )
                .await
                .assert_validation_error();
            }
        );
    });

    describe!("ログイン", {
        test!("ログインできる、誤ったパスワードは 401", async {
            let case = TestCase::new().await;
            let user = case.create_user("login").await;
            let res = case
                .post_json(
                    "/auth/login",
                    json!({ "email": user.email, "password": "pass1234" }),
                )
                .await;
            res.assert_ok()
                .assert_json_path("account.id", user.id.as_str());
            assert!(res.json_path("token").is_string());

            case.post_json(
                "/auth/login",
                json!({ "email": user.email, "password": "wrong" }),
            )
            .await
            .assert_error(StatusCode::UNAUTHORIZED, "INVALID_CREDENTIALS");
        });

        test!(
            "未登録メールのログインも 401 で同じ応答になる",
            async {
                let case = TestCase::new().await;
                case.post_json(
                    "/auth/login",
                    json!({ "email": "nobody@example.com", "password": "x" }),
                )
                .await
                .assert_error(StatusCode::UNAUTHORIZED, "INVALID_CREDENTIALS");
            }
        );
    });

    describe!("トークン", {
        test!("/auth/me は認証が必要で自分の情報を返す", async {
            let case = TestCase::new().await;
            let user = case.create_user("me").await;
            case.get_json("/auth/me").await.assert_unauthorized();
            case.acting_as(&user)
                .get_json("/auth/me")
                .await
                .assert_ok()
                .assert_json_path("account.id", user.id.as_str());
            case.request()
                .with_token("garbage")
                .get_json("/auth/me")
                .await
                .assert_unauthorized();
        });

        test!(
            "保護されたエンドポイントは認証なしで 401",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("na-owner").await;
                let id = case.community("no-auth").create(&owner).await;
                let member = "550e8400-e29b-41d4-a716-446655440000";
                let cases = [
                    ("POST", format!("/communities/{id}/members")),
                    ("DELETE", format!("/communities/{id}/members/me")),
                    ("DELETE", format!("/communities/{id}/members/{member}")),
                    (
                        "PATCH",
                        format!("/communities/{id}/members/{member}/approve"),
                    ),
                    (
                        "PATCH",
                        format!("/communities/{id}/members/{member}/reject"),
                    ),
                ];
                for (method, path) in cases {
                    let res = case.request().call(method, &path, None).await;
                    assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{method} {path}");
                }
                case.post_json(&format!("/communities/{id}/events"), event_payload(24, 26))
                    .await
                    .assert_unauthorized();
            }
        );

        test!(
            "改ざんされたトークンは、保護 API で 401、公開 GET では匿名扱い",
            async {
                let case = TestCase::new().await;
                let forged = || case.request().with_token("not.a.jwt");
                forged().get_json("/auth/me").await.assert_unauthorized();
                forged()
                    .get_json("/communities")
                    .await
                    .assert_ok()
                    .assert_json_path("total", 0);
            }
        );
    });
});
