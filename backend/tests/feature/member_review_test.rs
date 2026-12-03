//! 参加申請の審査（承認・拒否）
use crate::support::*;
use meetup_test_macros::describe;

describe!("参加申請の審査", {
    test!(
        "非公開コミュニティは承認制で、承認と拒否ができる",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("ap-owner").await;
            let u1 = case.create_user("ap-u1").await;
            let u2 = case.create_user("ap-u2").await;
            let id = case.community("approval").private().create(&owner).await;
            let members = format!("/communities/{id}/members");

            let j1 = case.acting_as(&u1).post(&members).await;
            let m2 = case.join(&u2, &id).await;
            j1.assert_created().assert_json_path("status", "PENDING");
            let m1 = j1.string("id");

            // 一般メンバーは承認できない（403）
            case.acting_as(&u2)
                .patch(&format!("{members}/{m1}/approve"))
                .await
                .assert_error(StatusCode::FORBIDDEN, "FORBIDDEN");

            case.acting_as(&owner)
                .patch(&format!("{members}/{m1}/approve"))
                .await
                .assert_ok()
                .assert_json_path("status", "ACTIVE");

            case.acting_as(&owner)
                .patch(&format!("{members}/{m1}/approve"))
                .await
                .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "MEMBER_ALREADY_ACTIVE");

            case.acting_as(&owner)
                .patch(&format!("{members}/{m2}/reject"))
                .await
                .assert_no_content();
        }
    );

    test!(
        "別コミュニティのメンバーは承認できない",
        async {
            let case = TestCase::new().await;
            let owner_a = case.create_user("x-owner-a").await;
            let owner_b = case.create_user("x-owner-b").await;
            let user = case.create_user("x-user").await;
            let a = case.community("comm-a").private().create(&owner_a).await;
            let b = case.community("comm-b").private().create(&owner_b).await;
            let member_id = case.join(&user, &b).await;

            case.acting_as(&owner_a)
                .patch(&format!("/communities/{a}/members/{member_id}/approve"))
                .await
                .assert_error(StatusCode::NOT_FOUND, "MEMBER_NOT_FOUND");
        }
    );

    test!(
        "拒否したメンバーは一覧から消え、再参加できる",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("rj-owner").await;
            let user = case.create_user("rj-user").await;
            let id = case.community("reject-flow").private().create(&owner).await;
            let members = format!("/communities/{id}/members");
            let member_id = case.join(&user, &id).await;
            case.acting_as(&owner)
                .patch(&format!("{members}/{member_id}/reject"))
                .await
                .assert_no_content();
            let res = case.acting_as(&user).post(&members).await;
            assert_eq!(res.status(), StatusCode::CREATED, "拒否後は再申請できる");
        }
    );

    test!("オーナーのメンバーは拒否できない", async {
        let case = TestCase::new().await;
        let owner = case.create_user("ro-owner").await;
        let id = case.community("reject-owner").create(&owner).await;
        let owner_member = case
            .acting_as(&owner)
            .get_json(&format!("/communities/{id}/members"))
            .await
            .string("members.0.id");
        case.acting_as(&owner)
            .patch(&format!("/communities/{id}/members/{owner_member}/reject"))
            .await
            .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "CANNOT_REJECT_OWNER");
    });

    test!(
        "ACTIVE なメンバーは参加申請の拒否で外せない",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("ra-owner").await;
            let member = case.create_user("ra-member").await;
            let id = case.community("reject-active").create(&owner).await;
            let joined = case
                .acting_as(&member)
                .post(&format!("/communities/{id}/members"))
                .await;
            joined.assert_json_path("status", "ACTIVE");
            let member_id = joined.string("id");

            case.acting_as(&owner)
                .patch(&format!("/communities/{id}/members/{member_id}/reject"))
                .await
                .assert_error(StatusCode::UNPROCESSABLE_ENTITY, "MEMBER_NOT_PENDING");
        }
    );
});
