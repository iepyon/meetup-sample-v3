//! Community の Action（作成・参加・脱退・審査・メンバー一覧）
use std::sync::{Arc, Mutex};

use meetup_backend::application::community::{
    ApproveMember, ApproveMemberError, CreateCommunity, CreateCommunityCommand,
    CreateCommunityError, JoinCommunity, JoinCommunityCommand, LeaveCommunity,
    LeaveCommunityCommand, LeaveCommunityError, ListMembers, ListMembersError,
    MAX_COMMUNITIES_PER_ACCOUNT, RejectMember, ReviewMemberCommand,
};
use meetup_backend::domain::account::AccountId;
use meetup_backend::domain::community::{
    CommunityCategory, CommunityDomainEvent, CommunityId, CommunityMember, CommunityVisibility,
    MemberId, MemberRole, MemberStatus, MembershipError,
};
use meetup_backend::domain::shared::{EventDispatcher, Page};
use meetup_test_macros::describe;

use super::fakes::InMemoryDatabase;

/// 発行されたイベントを記録するディスパッチャ
fn recording_dispatcher() -> (
    EventDispatcher<CommunityDomainEvent>,
    Arc<Mutex<Vec<CommunityDomainEvent>>>,
) {
    let dispatcher = EventDispatcher::default();
    let log = Arc::new(Mutex::new(Vec::new()));
    let sink = Arc::clone(&log);
    dispatcher.listen(move |e: &CommunityDomainEvent| sink.lock().unwrap().push(e.clone()));
    (dispatcher, log)
}

fn create_command(
    id: &str,
    name: &str,
    owner: &str,
    visibility: CommunityVisibility,
) -> CreateCommunityCommand {
    CreateCommunityCommand {
        id: CommunityId::new(id),
        owner_member_id: MemberId::new(format!("{id}-owner")),
        account_id: AccountId::new(owner),
        name: name.into(),
        description: None,
        category: CommunityCategory::Tech,
        visibility,
        now: InMemoryDatabase::now(),
    }
}

/// オーナー `owner` のコミュニティ `c1` を作る
async fn seed_community(db: &InMemoryDatabase, visibility: CommunityVisibility) {
    let events = EventDispatcher::default();
    CreateCommunity {
        communities: db,
        events: &events,
    }
    .execute(create_command("c1", "rust", "owner", visibility))
    .await
    .unwrap();
}

fn member(id: &str, account: &str, role: MemberRole, status: MemberStatus) -> CommunityMember {
    CommunityMember {
        id: MemberId::new(id),
        community_id: CommunityId::new("c1"),
        account_id: AccountId::new(account),
        role,
        status,
        created_at: InMemoryDatabase::now(),
    }
}

fn review(member_id: &str) -> ReviewMemberCommand {
    ReviewMemberCommand {
        community_id: CommunityId::new("c1"),
        member_id: MemberId::new(member_id),
        now: InMemoryDatabase::now(),
    }
}

describe!("Community の Action", {
    describe!("コミュニティ作成", {
        test!(
            "オーナー付きで保存し CommunityCreated を発行する",
            async {
                let db = InMemoryDatabase::default();
                let (events, log) = recording_dispatcher();
                let (community, owner) = CreateCommunity {
                    communities: &db,
                    events: &events,
                }
                .execute(create_command(
                    "c1",
                    "rust",
                    "a1",
                    CommunityVisibility::Public,
                ))
                .await
                .unwrap();
                assert_eq!(owner.role, MemberRole::Owner);
                assert_eq!(db.member_count(), 1);
                assert!(matches!(
                    log.lock().unwrap().as_slice(),
                    [CommunityDomainEvent::CommunityCreated { community_id, .. }] if *community_id == community.id
                ));
            }
        );

        test!("同名のコミュニティは DuplicateCommunityName", async {
            let db = InMemoryDatabase::default();
            seed_community(&db, CommunityVisibility::Public).await;
            let events = EventDispatcher::default();
            let result = CreateCommunity {
                communities: &db,
                events: &events,
            }
            .execute(create_command(
                "c2",
                "rust",
                "a2",
                CommunityVisibility::Public,
            ))
            .await;
            assert_eq!(
                result.err(),
                Some(CreateCommunityError::DuplicateCommunityName)
            );
        });

        test!(
            "作成数の上限に達すると名前の確認より先に TooManyCommunities",
            async {
                let db = InMemoryDatabase::default();
                let events = EventDispatcher::default();
                let action = CreateCommunity {
                    communities: &db,
                    events: &events,
                };
                for i in 0..MAX_COMMUNITIES_PER_ACCOUNT {
                    action
                        .execute(create_command(
                            &format!("c{i}"),
                            &format!("n{i}"),
                            "a1",
                            CommunityVisibility::Public,
                        ))
                        .await
                        .unwrap();
                }
                // 既存と同名でも、上限の判定が先
                let result = action
                    .execute(create_command(
                        "c-over",
                        "n0",
                        "a1",
                        CommunityVisibility::Public,
                    ))
                    .await;
                assert_eq!(result.err(), Some(CreateCommunityError::TooManyCommunities));
            }
        );
    });

    describe!("参加と脱退", {
        test!(
            "非公開コミュニティへの参加は PENDING で MemberApplicationSubmitted を発行する",
            async {
                let db = InMemoryDatabase::default();
                seed_community(&db, CommunityVisibility::Private).await;
                let (events, log) = recording_dispatcher();
                let joined = JoinCommunity {
                    communities: &db,
                    members: &db,
                    events: &events,
                }
                .execute(JoinCommunityCommand {
                    community_id: CommunityId::new("c1"),
                    account_id: AccountId::new("a1"),
                    member_id: MemberId::new("m1"),
                    now: InMemoryDatabase::now(),
                })
                .await
                .unwrap();
                assert_eq!(joined.status, MemberStatus::Pending);
                assert!(matches!(
                    log.lock().unwrap().as_slice(),
                    [CommunityDomainEvent::MemberApplicationSubmitted(_)]
                ));
            }
        );

        test!("オーナーは脱退できない", async {
            let db = InMemoryDatabase::default();
            seed_community(&db, CommunityVisibility::Public).await;
            let events = EventDispatcher::default();
            let result = LeaveCommunity {
                communities: &db,
                members: &db,
                events: &events,
            }
            .execute(LeaveCommunityCommand {
                community_id: CommunityId::new("c1"),
                account_id: AccountId::new("owner"),
                member_id: None,
                now: InMemoryDatabase::now(),
            })
            .await;
            assert_eq!(
                result,
                Err(LeaveCommunityError::Membership(
                    MembershipError::OwnerCannotLeave
                ))
            );
        });

        test!(
            "他人のメンバー ID を指定しても脱退させない",
            async {
                let db = InMemoryDatabase::default();
                seed_community(&db, CommunityVisibility::Public).await;
                db.seed_member(member("m1", "a1", MemberRole::Member, MemberStatus::Active));
                db.seed_member(member("m2", "a2", MemberRole::Member, MemberStatus::Active));
                let events = EventDispatcher::default();
                let result = LeaveCommunity {
                    communities: &db,
                    members: &db,
                    events: &events,
                }
                .execute(LeaveCommunityCommand {
                    community_id: CommunityId::new("c1"),
                    account_id: AccountId::new("a1"),
                    member_id: Some(MemberId::new("m2")),
                    now: InMemoryDatabase::now(),
                })
                .await;
                assert_eq!(result, Err(LeaveCommunityError::MemberNotFound));
                assert_eq!(db.member_count(), 3);
            }
        );
    });

    describe!("参加申請の審査", {
        test!(
            "承認すると ACTIVE になり、二度目は AlreadyActive",
            async {
                let db = InMemoryDatabase::default();
                seed_community(&db, CommunityVisibility::Private).await;
                db.seed_member(member(
                    "m1",
                    "a1",
                    MemberRole::Member,
                    MemberStatus::Pending,
                ));
                let events = EventDispatcher::default();
                let approve = ApproveMember {
                    communities: &db,
                    members: &db,
                    events: &events,
                };
                let approved = approve.execute(review("m1")).await.unwrap();
                assert_eq!(approved.status, MemberStatus::Active);
                assert_eq!(
                    approve.execute(review("m1")).await.err(),
                    Some(ApproveMemberError::Membership(
                        MembershipError::AlreadyActive
                    ))
                );
            }
        );

        test!(
            "他のコミュニティのメンバーは審査できない",
            async {
                let db = InMemoryDatabase::default();
                seed_community(&db, CommunityVisibility::Private).await;
                let mut outsider = member("m9", "a9", MemberRole::Member, MemberStatus::Pending);
                outsider.community_id = CommunityId::new("other");
                db.seed_member(outsider);
                let events = EventDispatcher::default();
                let result = ApproveMember {
                    communities: &db,
                    members: &db,
                    events: &events,
                }
                .execute(review("m9"))
                .await;
                assert_eq!(result.err(), Some(ApproveMemberError::MemberNotFound));
            }
        );

        test!(
            "拒否すると申請を削除し MemberRejected を発行する",
            async {
                let db = InMemoryDatabase::default();
                seed_community(&db, CommunityVisibility::Private).await;
                db.seed_member(member(
                    "m1",
                    "a1",
                    MemberRole::Member,
                    MemberStatus::Pending,
                ));
                let (events, log) = recording_dispatcher();
                RejectMember {
                    communities: &db,
                    members: &db,
                    events: &events,
                }
                .execute(review("m1"))
                .await
                .unwrap();
                assert_eq!(db.member_count(), 1, "オーナーだけが残る");
                assert!(matches!(
                    log.lock().unwrap().as_slice(),
                    [CommunityDomainEvent::MemberRejected(_)]
                ));
            }
        );
    });

    describe!("メンバー一覧", {
        test!(
            "非公開コミュニティは ACTIVE メンバー以外に存在を見せない",
            async {
                let db = InMemoryDatabase::default();
                seed_community(&db, CommunityVisibility::Private).await;
                db.seed_member(member(
                    "m1",
                    "a1",
                    MemberRole::Member,
                    MemberStatus::Pending,
                ));
                let list = ListMembers {
                    communities: &db,
                    members: &db,
                };
                let id = CommunityId::new("c1");
                for viewer in [
                    None,
                    Some(AccountId::new("a1")),
                    Some(AccountId::new("stranger")),
                ] {
                    let result = list.execute(&id, viewer.as_ref(), Page::default()).await;
                    assert_eq!(result.err(), Some(ListMembersError::CommunityNotFound));
                }
            }
        );

        test!(
            "承認待ちは審査できる閲覧者にだけ含め、accountId はメンバーにだけ公開する",
            async {
                let db = InMemoryDatabase::default();
                seed_community(&db, CommunityVisibility::Public).await;
                db.seed_member(member("m1", "a1", MemberRole::Member, MemberStatus::Active));
                db.seed_member(member(
                    "m2",
                    "a2",
                    MemberRole::Member,
                    MemberStatus::Pending,
                ));
                let list = ListMembers {
                    communities: &db,
                    members: &db,
                };
                let id = CommunityId::new("c1");

                let as_owner = list
                    .execute(&id, Some(&AccountId::new("owner")), Page::default())
                    .await
                    .unwrap();
                assert_eq!(as_owner.total, 3);
                assert_eq!(
                    as_owner.items[0].listing.status,
                    MemberStatus::Pending,
                    "PENDING が先頭"
                );

                let as_member = list
                    .execute(&id, Some(&AccountId::new("a1")), Page::default())
                    .await
                    .unwrap();
                assert_eq!(as_member.total, 2);
                assert!(as_member.items.iter().all(|i| i.expose_account_id));

                let as_guest = list.execute(&id, None, Page::default()).await.unwrap();
                assert_eq!(as_guest.total, 2);
                assert!(as_guest.items.iter().all(|i| !i.expose_account_id));
            }
        );
    });
});
