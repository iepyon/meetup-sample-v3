//! アカウントのドメインモデル（メールアドレスの値オブジェクト）
use meetup_backend::domain::account::{EMAIL_MAX_CHARS, Email, InvalidEmail};
use meetup_test_macros::describe;

describe!("メールアドレス", {
    test!("メールアドレスの形式を検証できる", {
        assert!(Email::is_valid("a@example.com"));
        assert!(!Email::is_valid("a@example"));
        assert!(!Email::is_valid("@example.com"));
        assert!(!Email::is_valid("a b@example.com"));
        assert!(!Email::is_valid("a@@example.com"));
        assert!(!Email::is_valid("a@.example.com"));
        assert!(!Email::is_valid("a@example.com."));
        assert!(!Email::is_valid("plain"));
    });

    test!("ASCII の大文字を小文字にそろえる", {
        assert_eq!(
            Email::parse("User@Example.COM").unwrap().as_str(),
            "user@example.com"
        );
    });

    test!("254 文字を超えるものは不正", {
        let long = format!("{}@example.com", "a".repeat(EMAIL_MAX_CHARS));
        assert_eq!(Email::parse(&long), Err(InvalidEmail));
    });
});

describe!("アカウント", {
    test!(
        "デバッグ出力にパスワードハッシュを含めない",
        {
            use meetup_backend::domain::account::{Account, AccountId, NewAccount};
            let account = Account::register(NewAccount {
                id: AccountId::new("a1"),
                name: "太郎".into(),
                email: Email::parse("taro@example.com").unwrap(),
                password_hash: "$2b$10$hash-value".into(),
                created_at: chrono::Utc::now(),
            });
            let printed = format!("{account:?}");
            assert!(!printed.contains("hash-value"), "{printed}");
            assert!(printed.contains("taro@example.com"));
        }
    );
});
