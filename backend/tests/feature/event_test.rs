//! イベント（作成・一覧と公開範囲）
use crate::support::*;
use meetup_test_macros::describe;

describe!("イベント", {
    describe!("作成", {
        test!(
            "オーナーはイベントを DRAFT で作成でき、作成者だけが一覧で見える",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("ev-owner").await;
                let id = case.community("ev-comm").create(&owner).await;
                let path = format!("/communities/{id}/events");

                case.acting_as(&owner)
                    .post_json(&path, event_payload(24, 26))
                    .await
                    .assert_created()
                    .assert_json_path("event.status", "DRAFT");

                let res = case.get_json(&path).await;
                assert_eq!(res.json_path("total"), 0, "DRAFT は未ログインには見えない");
                case.acting_as(&owner)
                    .get_json(&path)
                    .await
                    .assert_json_path("total", 1)
                    .assert_json_path("events.0.title", "もくもく会");
            }
        );

        test!("一般メンバーはイベントを作成できない", async {
            let case = TestCase::new().await;
            let owner = case.create_user("em-owner").await;
            let member = case.create_user("em-member").await;
            let id = case.community("em-comm").create(&owner).await;
            case.join(&member, &id).await;

            case.acting_as(&member)
                .post_json(&format!("/communities/{id}/events"), event_payload(24, 26))
                .await
                .assert_error(StatusCode::FORBIDDEN, "FORBIDDEN");
        });

        test!("過去の開始日時と終了前後の不整合は 422", async {
            let case = TestCase::new().await;
            let owner = case.create_user("ed-owner").await;
            let id = case.community("ed-comm").create(&owner).await;
            let path = format!("/communities/{id}/events");

            case.acting_as(&owner)
                .post_json(&path, event_payload(-2, 1))
                .await
                .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "EVENT_DATE_IN_PAST");

            case.acting_as(&owner)
                .post_json(&path, event_payload(5, 3))
                .await
                .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "EVENT_END_BEFORE_START");
        });

        test!("イベントの入力検証は 400", async {
            let case = TestCase::new().await;
            let owner = case.create_user("ev-val").await;
            let id = case.community("ev-val-comm").create(&owner).await;
            let mut body = event_payload(24, 26);
            body["capacity"] = json!(0);
            case.acting_as(&owner)
                .post_json(&format!("/communities/{id}/events"), body)
                .await
                .assert_validation_error();
        });
    });

    describe!("一覧と公開範囲", {
        test!(
            "非公開コミュニティのイベント一覧は非メンバーに 404",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("pe-owner").await;
                let outsider = case.create_user("pe-out").await;
                let id = case
                    .community("private-events")
                    .private()
                    .create(&owner)
                    .await;
                let path = format!("/communities/{id}/events");

                case.get_json(&path).await.assert_not_found();
                case.acting_as(&outsider)
                    .get_json(&path)
                    .await
                    .assert_not_found();
                case.acting_as(&owner).get_json(&path).await.assert_ok();
            }
        );

        test!(
            "存在しないコミュニティのイベント一覧は 404",
            async {
                let case = TestCase::new().await;
                case.get_json("/communities/550e8400-e29b-41d4-a716-446655440000/events")
                    .await
                    .assert_error(StatusCode::NOT_FOUND, "COMMUNITY_NOT_FOUND");
            }
        );

        test!(
            "PUBLISHED のイベントは未ログインにも見える",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("pub-owner").await;
                let id = case.community("pub-events").create(&owner).await;
                let path = format!("/communities/{id}/events");
                case.acting_as(&owner)
                    .post_json(&path, event_payload(24, 26))
                    .await
                    .assert_created();
                sqlx::query("UPDATE events SET status = ?")
                    .bind("PUBLISHED")
                    .execute(case.pool())
                    .await
                    .expect("publish events");

                case.get_json(&path)
                    .await
                    .assert_json_path("total", 1)
                    .assert_json_path("events.0.status", "PUBLISHED");
            }
        );
    });
});
