//! FormRequest（ルートパラメータ・クエリ・ボディの検証と変換）
use std::collections::HashMap;

use meetup_backend::app::http::requests::{
    FormRequest, IndexCommunityRequest, MemberRequest, RegisterRequest, RequestInput,
    StoreCommunityRequest, StoreEventRequest,
};
use meetup_backend::domain::community::{CommunityCategory, CommunityVisibility};
use meetup_backend::domain::event::EventFormat;
use meetup_backend::domain::shared::Page;
use meetup_test_macros::describe;

const UUID: &str = "550e8400-e29b-41d4-a716-446655440000";

fn params(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

fn error_message<T>(result: Result<T, meetup_backend::app::exceptions::ApiError>) -> String {
    match result {
        Ok(_) => panic!("検証エラーになるはず"),
        Err(e) => e.message,
    }
}

describe!("リクエストの検証", {
    test!(
        "登録リクエストはメールアドレスを小文字にそろえる",
        {
            let input = RequestInput::new(
                HashMap::new(),
                None,
                r#"{"name":"太郎","email":"Taro@Example.com","password":"pass1234"}"#,
            );
            let request = RegisterRequest::validate(&input).unwrap();
            assert_eq!(request.name, "太郎");
            assert_eq!(request.email.as_str(), "taro@example.com");
        }
    );

    test!("ボディが JSON でなければ INVALID_JSON", {
        let input = RequestInput::new(HashMap::new(), None, "{oops");
        let error = RegisterRequest::validate(&input).err().unwrap();
        assert_eq!(error.code, "INVALID_JSON");
    });

    test!(
        "コミュニティ作成リクエストを列挙型に変換する",
        {
            let input = RequestInput::new(
                HashMap::new(),
                None,
                r#"{"name":"rust","category":"HOBBY","visibility":"PRIVATE"}"#,
            );
            let request = StoreCommunityRequest::validate(&input).unwrap();
            assert_eq!(request.category, CommunityCategory::Hobby);
            assert_eq!(request.visibility, CommunityVisibility::Private);
            assert_eq!(request.description, None);
        }
    );

    test!(
        "一覧のクエリはページ指定・カテゴリ・member=me の順に検証する",
        {
            let ok = RequestInput::new(HashMap::new(), Some("category=TECH&member=me&limit=5"), "");
            let request = IndexCommunityRequest::validate(&ok).unwrap();
            assert_eq!(request.page, Page::new(5, 0));
            assert_eq!(request.category, Some(CommunityCategory::Tech));
            assert!(request.member_me);

            let bad_page = RequestInput::new(HashMap::new(), Some("limit=999&category=X"), "");
            assert!(error_message(IndexCommunityRequest::validate(&bad_page)).contains("limit"));
            let bad_category = RequestInput::new(HashMap::new(), Some("category=X"), "");
            assert_eq!(
                error_message(IndexCommunityRequest::validate(&bad_category)),
                "request/query/category must be equal to one of the allowed values: TECH, BUSINESS, HOBBY"
            );
            let bad_member = RequestInput::new(HashMap::new(), Some("member=you"), "");
            assert!(error_message(IndexCommunityRequest::validate(&bad_member)).contains("member"));
        }
    );

    test!(
        "ルートパラメータは UUID 形式で、名前をエラーに含める",
        {
            let ok = RequestInput::new(params(&[("id", UUID), ("memberId", UUID)]), None, "");
            assert_eq!(
                MemberRequest::validate(&ok).unwrap().member_id.as_str(),
                UUID
            );
            let bad = RequestInput::new(params(&[("id", UUID), ("memberId", "me")]), None, "");
            assert_eq!(
                error_message(MemberRequest::validate(&bad)),
                "request/params/memberId must match format \"uuid\""
            );
        }
    );

    test!(
        "イベント作成はパスを先に、次にボディを検証する",
        {
            let body = r#"{"title":"t","startsAt":"2030-01-01T10:00:00Z","endsAt":"2030-01-01T12:00:00Z","format":"HYBRID","capacity":10}"#;
            let ok = RequestInput::new(params(&[("id", UUID)]), None, body);
            let request = StoreEventRequest::validate(&ok).unwrap();
            assert_eq!(request.format, EventFormat::Hybrid);
            assert_eq!(request.capacity, 10);

            let bad_path = RequestInput::new(params(&[("id", "x")]), None, "{oops");
            assert!(error_message(StoreEventRequest::validate(&bad_path)).contains("params/id"));
        }
    );
});
