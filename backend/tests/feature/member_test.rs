//! メンバー（参加・脱退・ロールと権限）
use crate::support::*;
use meetup_test_macros::describe;

describe!("メンバー", {
    describe!("参加と脱退", {
        test!(
            "公開コミュニティへの参加は ACTIVE、重複参加は 409、脱退できる",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("j-owner").await;
                let user = case.create_user("j-user").await;
                let id = case.community("open").create(&owner).await;
                let members = format!("/communities/{id}/members");

                case.acting_as(&user)
                    .post(&members)
                    .await
                    .assert_created()
                    .assert_json_path("status", "ACTIVE")
                    .assert_json_path("role", "MEMBER");

                case.acting_as(&user)
                    .post(&members)
                    .await
                    .assert_error(StatusCode::CONFLICT, "ALREADY_MEMBER");

                case.acting_as(&user)
                    .delete(&format!("{members}/me"))
                    .await
                    .assert_ok();
                case.acting_as(&user)
                    .delete(&format!("{members}/me"))
                    .await
                    .assert_error(StatusCode::NOT_FOUND, "MEMBER_NOT_FOUND");
            }
        );

        test!("オーナーは脱退できない", async {
            let case = TestCase::new().await;
            let owner = case.create_user("ol-owner").await;
            let id = case.community("no-leave").create(&owner).await;
            case.acting_as(&owner)
                .delete(&format!("/communities/{id}/members/me"))
                .await
                .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "OWNER_CANNOT_LEAVE");
        });

        test!(
            "メンバー ID 指定の脱退は本人のメンバー ID のみ有効",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("id-owner").await;
                let user = case.create_user("id-user").await;
                let other = case.create_user("id-other").await;
                let id = case.community("by-id").create(&owner).await;
                let members = format!("/communities/{id}/members");
                let member_id = case.join(&user, &id).await;
                case.join(&other, &id).await;

                let res = case
                    .acting_as(&other)
                    .delete(&format!("{members}/{member_id}"))
                    .await;
                assert_eq!(
                    res.status(),
                    StatusCode::NOT_FOUND,
                    "他人のメンバーIDでは脱退できない"
                );
                case.acting_as(&user)
                    .delete(&format!("{members}/{member_id}"))
                    .await
                    .assert_ok();
            }
        );

        test!(
            "別コミュニティのメンバー ID では脱退できない",
            async {
                let case = TestCase::new().await;
                let owner_a = case.create_user("lc-oa").await;
                let owner_b = case.create_user("lc-ob").await;
                let user = case.create_user("lc-user").await;
                let a = case.community("lc-a").create(&owner_a).await;
                let b = case.community("lc-b").create(&owner_b).await;
                let member_in_a = case.join(&user, &a).await;
                case.join(&user, &b).await;

                // パスは B だが、メンバーID は A のもの → 404 で、B の所属は維持される
                case.acting_as(&user)
                    .delete(&format!("/communities/{b}/members/{member_in_a}"))
                    .await
                    .assert_not_found();
                let res = case
                    .acting_as(&user)
                    .delete(&format!("/communities/{b}/members/me"))
                    .await;
                assert_eq!(
                    res.status(),
                    StatusCode::OK,
                    "B の所属は削除されていなかった"
                );
            }
        );
    });

    describe!("ロールと権限", {
        test!(
            "ADMIN は承認とイベント作成ができ、PENDING と非メンバーは 403",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("ad-owner").await;
                let admin = case.create_user("ad-admin").await;
                let pending = case.create_user("ad-pending").await;
                let outsider = case.create_user("ad-out").await;
                let id = case.community("admin-role").private().create(&owner).await;
                let members = format!("/communities/{id}/members");

                let admin_id = case.join(&admin, &id).await;
                let pending_id = case.join(&pending, &id).await;
                // ADMIN を付与する API は無いため、DB で昇格させる
                case.promote_to_admin(&admin_id).await;

                let events = format!("/communities/{id}/events");
                for who in [&pending, &outsider] {
                    case.acting_as(who)
                        .post_json(&events, event_payload(24, 26))
                        .await
                        .assert_forbidden();
                }
                case.acting_as(&admin)
                    .post_json(&events, event_payload(24, 26))
                    .await
                    .assert_created();

                case.acting_as(&admin)
                    .patch(&format!("{members}/{pending_id}/approve"))
                    .await
                    .assert_ok();
            }
        );

        test!(
            "承認待ちのメンバーは管理ロールでも承認できない",
            async {
                let case = TestCase::new().await;
                let owner = case.create_user("pa2-owner").await;
                let pending_admin = case.create_user("pa2-admin").await;
                let applicant = case.create_user("pa2-applicant").await;
                let id = case
                    .community("pending-admin-role")
                    .private()
                    .create(&owner)
                    .await;
                let members = format!("/communities/{id}/members");
                let admin_id = case.join(&pending_admin, &id).await;
                // ロールだけ ADMIN にし、status は PENDING のままにする
                case.update_member(&admin_id, "ADMIN", "PENDING").await;
                let target = case.join(&applicant, &id).await;

                case.acting_as(&pending_admin)
                    .patch(&format!("{members}/{target}/approve"))
                    .await
                    .assert_forbidden();
            }
        );
    });
});
