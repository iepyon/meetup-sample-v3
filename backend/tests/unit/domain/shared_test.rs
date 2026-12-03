//! 共有カーネル（列挙型・ID・ページング・イベントディスパッチャ）
use std::sync::{Arc, Mutex};

use meetup_backend::domain::community::{CommunityId, CommunityVisibility, MemberRole};
use meetup_backend::domain::shared::{EventDispatcher, Page, Paginated};
use meetup_test_macros::describe;

describe!("共有カーネル", {
    describe!("列挙型", {
        test!(
            "文字列との相互変換ができ、未知の値は None",
            {
                assert_eq!(MemberRole::Owner.as_str(), "OWNER");
                assert_eq!(MemberRole::parse("ADMIN"), Some(MemberRole::Admin));
                assert_eq!(MemberRole::parse("admin"), None);
                assert_eq!(CommunityVisibility::ALL, &["PUBLIC", "PRIVATE"]);
                assert_eq!(CommunityVisibility::Private.to_string(), "PRIVATE");
            }
        );
    });

    describe!("エンティティ ID", {
        test!(
            "同じ値の ID は等しく、文字列として表示できる",
            {
                let id = CommunityId::new("c-1");
                assert_eq!(id, CommunityId::new("c-1"));
                assert_eq!(id.as_str(), "c-1");
                assert_eq!(id.to_string(), "c-1");
                assert_eq!(id.into_inner(), "c-1");
            }
        );
    });

    describe!("ページング", {
        test!("既定は 20 件・先頭から", {
            assert_eq!(Page::default(), Page::new(20, 0));
        });

        test!("要素を変換しても総件数は保たれる", {
            let page = Paginated::new(vec![1, 2], 10).map(|n| n * 10);
            assert_eq!(page, Paginated::new(vec![10, 20], 10));
        });
    });

    describe!("イベントディスパッチャ", {
        test!("リスナーがいなくても発行できる", {
            EventDispatcher::<u32>::default().dispatch(&1);
        });

        test!(
            "複数のリスナーが登録順にイベントを受け取る",
            {
                let dispatcher = EventDispatcher::<u32>::default();
                let log = Arc::new(Mutex::new(Vec::new()));
                for name in ["a", "b"] {
                    let log = Arc::clone(&log);
                    dispatcher.listen(move |e| log.lock().unwrap().push(format!("{name}{e}")));
                }
                dispatcher.dispatch(&1);
                dispatcher.dispatch(&2);
                assert_eq!(*log.lock().unwrap(), vec!["a1", "b1", "a2", "b2"]);
            }
        );
    });
});
