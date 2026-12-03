//! メンバー一覧（公開範囲・承認待ちの申請者の見え方・並び順）
use crate::support::*;
use meetup_test_macros::describe;

describe!("メンバー一覧", {
    test!(
        "メンバー一覧の accountId は ACTIVE メンバーにだけ見える",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("ls-owner").await;
            let outsider = case.create_user("ls-out").await;
            let id = case.community("listing").create(&owner).await;
            let path = format!("/communities/{id}/members");

            case.get_json(&path)
                .await
                .assert_ok()
                .assert_json_path("total", 1)
                .assert_json_path("members.0.accountName", "ls-owner")
                .assert_json_missing("members.0.accountId");

            case.acting_as(&outsider)
                .get_json(&path)
                .await
                .assert_json_missing("members.0.accountId");

            case.acting_as(&owner)
                .get_json(&path)
                .await
                .assert_json_path("members.0.accountId", owner.id.as_str());
        }
    );

    test!(
        "非公開コミュニティのメンバー一覧は非メンバーに 404",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("pl-owner").await;
            let id = case
                .community("private-list")
                .private()
                .create(&owner)
                .await;
            let path = format!("/communities/{id}/members");
            case.get_json(&path).await.assert_not_found();
            case.acting_as(&owner).get_json(&path).await.assert_ok();
        }
    );

    test!(
        "オーナーのメンバー一覧には承認待ちの申請者が含まれる",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("pd-owner").await;
            let applicant = case.create_user("pd-applicant").await;
            let id = case
                .community("pending-owner")
                .private()
                .create(&owner)
                .await;
            let path = format!("/communities/{id}/members");
            case.join(&applicant, &id).await;

            let res = case.acting_as(&owner).get_json(&path).await;
            res.assert_ok()
                .assert_json_path("total", 2)
                .assert_json_count("members", 2);
            let members = res.json_path("members");
            let pending: Vec<&Value> = members
                .as_array()
                .into_iter()
                .flatten()
                .filter(|m| m["status"] == "PENDING")
                .collect();
            assert_eq!(pending.len(), 1);
            assert_eq!(pending[0]["accountName"], "pd-applicant");
        }
    );

    test!(
        "管理者のメンバー一覧には承認待ちの申請者が含まれる",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("pa-owner").await;
            let admin = case.create_user("pa-admin").await;
            let applicant = case.create_user("pa-applicant").await;
            let id = case
                .community("pending-admin")
                .private()
                .create(&owner)
                .await;
            let path = format!("/communities/{id}/members");
            let admin_id = case.join(&admin, &id).await;
            // ADMIN を付与する API は無いため、DB で昇格させる
            case.promote_to_admin(&admin_id).await;
            case.join(&applicant, &id).await;

            let res = case.acting_as(&admin).get_json(&path).await;
            res.assert_ok()
                .assert_json_path("total", 3)
                .assert_json_count("members", 3);
            let members = res.json_path("members");
            assert!(
                members
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|m| m["status"] == "PENDING" && m["accountName"] == "pa-applicant")
            );
        }
    );

    test!(
        "承認待ちの申請者はメンバー一覧の先頭に並ぶ",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("po-owner").await;
            let applicant = case.create_user("po-applicant").await;
            let id = case
                .community("pending-order")
                .private()
                .create(&owner)
                .await;
            let path = format!("/communities/{id}/members");
            case.join(&applicant, &id).await;

            // 申請はオーナーより後に作られるが、1 件目のページに入る
            case.acting_as(&owner)
                .get_json(&format!("{path}?limit=1"))
                .await
                .assert_ok()
                .assert_json_path("total", 2)
                .assert_json_path("members.0.status", "PENDING")
                .assert_json_path("members.0.accountName", "po-applicant");
        }
    );

    test!(
        "承認待ちの申請者本人には非公開コミュニティのメンバー一覧が 404",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("ps-owner").await;
            let applicant = case.create_user("ps-applicant").await;
            let id = case
                .community("pending-self")
                .private()
                .create(&owner)
                .await;
            let path = format!("/communities/{id}/members");
            case.join(&applicant, &id).await;

            case.acting_as(&applicant)
                .get_json(&path)
                .await
                .assert_not_found();
        }
    );

    test!(
        "一般メンバーのメンバー一覧には承認待ちの申請者が含まれない",
        async {
            let case = TestCase::new().await;
            let owner = case.create_user("pm-owner").await;
            let member = case.create_user("pm-member").await;
            let applicant = case.create_user("pm-applicant").await;
            let id = case
                .community("pending-member")
                .private()
                .create(&owner)
                .await;
            let path = format!("/communities/{id}/members");
            let member_id = case.join(&member, &id).await;
            case.acting_as(&owner)
                .patch(&format!("{path}/{member_id}/approve"))
                .await;
            case.join(&applicant, &id).await;

            let res = case.acting_as(&member).get_json(&path).await;
            res.assert_ok()
                .assert_json_path("total", 2)
                .assert_json_count("members", 2);
            let members = res.json_path("members");
            assert!(
                members
                    .as_array()
                    .into_iter()
                    .flatten()
                    .all(|m| m["status"] == "ACTIVE")
            );
        }
    );
});
