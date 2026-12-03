//! コミュニティ（作成・一覧・閲覧）
use crate::support::*;
use meetup_test_macros::describe;

describe!("コミュニティ", {
    describe!("作成", {
        test!("コミュニティを作成して取得できる", async {
            let case = TestCase::new().await;
            let owner = case.create_user("owner").await;
            let id = case.community("Rust 勉強会").create(&owner).await;
            case.get_json(&format!("/communities/{id}"))
                .await
                .assert_ok()
                .assert_json_path("community.name", "Rust 勉強会")
                .assert_json_path("community.description", "説明");
        });

        test!("未ログインでのコミュニティ作成は 401", async {
            let case = TestCase::new().await;
            case.post_json(
                "/communities",
                json!({ "name": "n", "category": "TECH", "visibility": "PUBLIC" }),
            )
            .await
            .assert_unauthorized();
        });

        test!("同名コミュニティは 409、作成上限は 422", async {
            let case = TestCase::new().await;
            let owner = case.create_user("limit").await;
            case.community("same").create(&owner).await;
            case.acting_as(&owner)
                .post_json(
                    "/communities",
                    json!({ "name": "same", "category": "TECH", "visibility": "PUBLIC" }),
                )
                .await
                .assert_error(StatusCode::CONFLICT, "DUPLICATE_COMMUNITY_NAME");

            for i in 1..10 {
                case.community(&format!("c{i}")).create(&owner).await;
            }
            case.acting_as(&owner)
                .post_json(
                    "/communities",
                    json!({ "name": "eleventh", "category": "TECH", "visibility": "PUBLIC" }),
                )
                .await
                .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "TOO_MANY_COMMUNITIES");
        });

        test!(
            "作成上限に達したら既存の名前でも 422 で名前の存在を明かさない",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("limit-hide").await;
                let other = case.create_user("limit-other").await;
                case.community("secret-name").private().create(&other).await;
                for i in 0..10 {
                    case.community(&format!("h{i}")).create(&owner).await;
                }
                case.acting_as(&owner)
                    .post_json(
                        "/communities",
                        json!({ "name": "secret-name", "category": "TECH", "visibility": "PUBLIC" }),
                    )
                    .await
                    .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "TOO_MANY_COMMUNITIES");
            }
        );

        test!("コミュニティ作成の入力不備は 400", async {
            let case = TestCase::new().await;
            let owner = case.create_user("cv-owner").await;
            for body in [
                json!({ "category": "TECH", "visibility": "PUBLIC" }),
                json!({ "name": "", "category": "TECH", "visibility": "PUBLIC" }),
                json!({ "name": "x".repeat(101), "category": "TECH", "visibility": "PUBLIC" }),
                json!({ "name": "n", "category": "NOPE", "visibility": "PUBLIC" }),
                json!({ "name": "n", "category": "TECH", "visibility": "NOPE" }),
            ] {
                let res = case
                    .acting_as(&owner)
                    .post_json("/communities", body.clone())
                    .await;
                assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{body}");
            }
        });
    });

    describe!("一覧", {
        test!(
            "一覧は公開のみ、カテゴリで絞れ、member=me で自分の所属のみ",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("lister").await;
                case.community("public-tech").create(&owner).await;
                case.community("private-one").private().create(&owner).await;
                case.community("public-hobby")
                    .category("HOBBY")
                    .create(&owner)
                    .await;

                let res = case.get_json("/communities").await;
                assert_eq!(
                    res.json_path("total"),
                    2,
                    "非公開は一覧に出ない: {}",
                    res.json()
                );

                case.get_json("/communities?category=HOBBY")
                    .await
                    .assert_json_path("total", 1)
                    .assert_json_path("communities.0.name", "public-hobby");

                case.get_json("/communities?member=me")
                    .await
                    .assert_unauthorized();
                case.acting_as(&owner)
                    .get_json("/communities?member=me")
                    .await
                    .assert_json_path("total", 3);

                case.get_json("/communities?limit=101")
                    .await
                    .assert_status(StatusCode::BAD_REQUEST);
            }
        );

        test!(
            "ページネーションで件数と total が整合する",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("pg-owner").await;
                for i in 0..3 {
                    case.community(&format!("pg-{i}")).create(&owner).await;
                }
                case.get_json("/communities?limit=2&offset=1")
                    .await
                    .assert_json_count("communities", 2)
                    .assert_json_path("total", 3);
                case.get_json("/communities?limit=100").await.assert_ok();
                for bad in ["limit=-1", "limit=abc", "offset=-1"] {
                    let res = case.get_json(&format!("/communities?{bad}")).await;
                    assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{bad}");
                }
            }
        );

        test!(
            "一覧 API は参加で増えた件数と total が一致する",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("tt-owner").await;
                let id = case.community("total-check").create(&owner).await;
                for i in 0..3 {
                    let u = case.create_user(&format!("tt-u{i}")).await;
                    case.join(&u, &id).await;
                }
                case.get_json(&format!("/communities/{id}/members?limit=2&offset=1"))
                    .await
                    .assert_json_count("members", 2)
                    .assert_json_path("total", 4);
            }
        );
    });

    describe!("閲覧", {
        test!(
            "非公開コミュニティはメンバー以外には 404",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("priv-owner").await;
                let other = case.create_user("priv-other").await;
                let id = case.community("secret").private().create(&owner).await;
                let path = format!("/communities/{id}");
                case.get_json(&path).await.assert_not_found();
                case.acting_as(&other)
                    .get_json(&path)
                    .await
                    .assert_not_found();
                case.acting_as(&owner).get_json(&path).await.assert_ok();
            }
        );

        test!(
            "承認待ちの申請者は非公開コミュニティを閲覧できない",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("pd-owner").await;
                let applicant = case.create_user("pd-app").await;
                let id = case
                    .community("pending-view")
                    .private()
                    .create(&owner)
                    .await;
                let joined = case
                    .acting_as(&applicant)
                    .post(&format!("/communities/{id}/members"))
                    .await;
                joined.assert_json_path("status", "PENDING");

                case.acting_as(&applicant)
                    .get_json(&format!("/communities/{id}"))
                    .await
                    .assert_not_found();

                let member_id = joined.string("id");
                case.acting_as(&owner)
                    .patch(&format!("/communities/{id}/members/{member_id}/approve"))
                    .await;
                let res = case
                    .acting_as(&applicant)
                    .get_json(&format!("/communities/{id}"))
                    .await;
                assert_eq!(res.status(), StatusCode::OK, "承認後は閲覧できる");
            }
        );
    });
});
