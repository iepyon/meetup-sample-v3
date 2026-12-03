//! コミュニティとメンバーシップのドメインモデル
use chrono::Utc;
use meetup_backend::domain::account::AccountId;
use meetup_backend::domain::community::{
    Community, CommunityCategory, CommunityId, CommunityMember, CommunityVisibility, MANAGER_ROLES,
    MemberId, MemberRole, MemberStatus, MembershipError, NewCommunity,
};
use meetup_test_macros::describe;

fn community(visibility: CommunityVisibility) -> Community {
    Community {
        id: CommunityId::new("c1"),
        name: "n".into(),
        description: None,
        category: CommunityCategory::Tech,
        visibility,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

fn member(role: MemberRole, status: MemberStatus) -> CommunityMember {
    CommunityMember {
        id: MemberId::new("m1"),
        community_id: CommunityId::new("c1"),
        account_id: AccountId::new("a1"),
        role,
        status,
        created_at: Utc::now(),
    }
}

describe!("コミュニティのドメインモデル", {
    describe!("作成", {
        test!(
            "コミュニティ作成でオーナーが ACTIVE になる",
            {
                let (community, owner) = Community::create(NewCommunity {
                    id: CommunityId::new("c"),
                    name: "n".into(),
                    description: None,
                    category: CommunityCategory::Hobby,
                    visibility: CommunityVisibility::Public,
                    owner_account_id: AccountId::new("a"),
                    owner_member_id: MemberId::new("m"),
                    now: Utc::now(),
                });
                assert_eq!(owner.community_id, community.id);
                assert_eq!(owner.account_id, AccountId::new("a"));
                assert_eq!(owner.role, MemberRole::Owner);
                assert_eq!(owner.status, MemberStatus::Active);
                assert_eq!(community.created_at, community.updated_at);
            }
        );
    });

    describe!("参加", {
        test!("公開コミュニティへの参加は ACTIVE になる", {
            let m = community(CommunityVisibility::Public).admit(
                AccountId::new("a"),
                MemberId::new("m"),
                Utc::now(),
            );
            assert_eq!(m.status, MemberStatus::Active);
            assert_eq!(m.role, MemberRole::Member);
            assert_eq!(m.community_id, CommunityId::new("c1"));
        });

        test!(
            "非公開コミュニティへの参加は PENDING になる",
            {
                let m = community(CommunityVisibility::Private).admit(
                    AccountId::new("a"),
                    MemberId::new("m"),
                    Utc::now(),
                );
                assert_eq!(m.status, MemberStatus::Pending);
            }
        );
    });

    describe!("閲覧", {
        test!("公開コミュニティは誰でも閲覧できる", {
            assert!(community(CommunityVisibility::Public).is_visible_to(None));
        });

        test!(
            "非公開コミュニティは ACTIVE メンバーだけが閲覧できる",
            {
                let private = community(CommunityVisibility::Private);
                assert!(!private.is_visible_to(None));
                assert!(
                    !private
                        .is_visible_to(Some(&member(MemberRole::Member, MemberStatus::Pending)))
                );
                assert!(
                    private.is_visible_to(Some(&member(MemberRole::Member, MemberStatus::Active)))
                );
            }
        );
    });
});

describe!("メンバーシップのドメインモデル", {
    test!("オーナーは脱退できない", {
        assert_eq!(
            member(MemberRole::Owner, MemberStatus::Active).ensure_can_leave(),
            Err(MembershipError::OwnerCannotLeave)
        );
        assert!(
            member(MemberRole::Member, MemberStatus::Active)
                .ensure_can_leave()
                .is_ok()
        );
    });

    test!(
        "PENDING のメンバーを承認すると ACTIVE になる",
        {
            let approved = member(MemberRole::Member, MemberStatus::Pending)
                .approve()
                .unwrap();
            assert_eq!(approved.status, MemberStatus::Active);
            assert_eq!(approved.role, MemberRole::Member);
        }
    );

    test!("既に ACTIVE のメンバーは承認できない", {
        assert_eq!(
            member(MemberRole::Member, MemberStatus::Active).approve(),
            Err(MembershipError::AlreadyActive)
        );
    });

    test!("オーナーは拒否できない", {
        assert_eq!(
            member(MemberRole::Owner, MemberStatus::Active).ensure_rejectable(),
            Err(MembershipError::CannotRejectOwner)
        );
        assert!(
            member(MemberRole::Member, MemberStatus::Pending)
                .ensure_rejectable()
                .is_ok()
        );
    });

    test!("ACTIVE なメンバーは拒否できない", {
        for role in [MemberRole::Member, MemberRole::Admin] {
            assert_eq!(
                member(role, MemberStatus::Active).ensure_rejectable(),
                Err(MembershipError::NotPending)
            );
        }
    });

    test!(
        "PENDING のメンバーは指定ロールを持っていても権限を持たない",
        {
            assert!(member(MemberRole::Admin, MemberStatus::Active).has_active_role(MANAGER_ROLES));
            assert!(
                !member(MemberRole::Admin, MemberStatus::Pending).has_active_role(MANAGER_ROLES)
            );
            assert!(
                !member(MemberRole::Member, MemberStatus::Active).has_active_role(MANAGER_ROLES)
            );
        }
    );

    test!(
        "ACTIVE なオーナーと管理者は承認待ちの申請を審査できる",
        {
            assert!(member(MemberRole::Owner, MemberStatus::Active).can_review_applications());
            assert!(member(MemberRole::Admin, MemberStatus::Active).can_review_applications());
        }
    );

    test!(
        "一般メンバーと PENDING のメンバーは承認待ちの申請を審査できない",
        {
            assert!(!member(MemberRole::Member, MemberStatus::Active).can_review_applications());
            assert!(!member(MemberRole::Member, MemberStatus::Pending).can_review_applications());
            assert!(!member(MemberRole::Admin, MemberStatus::Pending).can_review_applications());
        }
    );
});
