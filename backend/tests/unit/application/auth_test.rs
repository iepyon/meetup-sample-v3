//! Auth の Action（登録・ログイン・アカウント取得）
use std::sync::atomic::Ordering;

use meetup_backend::application::auth::{
    AttemptLogin, GetAccount, GetAccountError, LoginError, RegisterAccount, RegisterAccountCommand,
    RegisterAccountError,
};
use meetup_backend::domain::account::{AccountId, Email};
use meetup_test_macros::describe;

use super::fakes::{FakeHasher, InMemoryDatabase};

fn command(id: &str, email: &str) -> RegisterAccountCommand {
    RegisterAccountCommand {
        id: AccountId::new(id),
        name: "太郎".into(),
        email: Email::parse(email).unwrap(),
        password: "pass1234".into(),
        now: InMemoryDatabase::now(),
    }
}

describe!("Auth の Action", {
    describe!("アカウント登録", {
        test!("パスワードはハッシュにして保存する", async {
            let db = InMemoryDatabase::default();
            let hasher = FakeHasher::default();
            let action = RegisterAccount {
                accounts: &db,
                hasher: &hasher,
            };
            let account = action
                .execute(command("a1", "taro@example.com"))
                .await
                .unwrap();
            assert_eq!(account.password_hash, "hashed:pass1234");
            assert_eq!(db.accounts.lock().unwrap().len(), 1);
        });

        test!("登録済みのメールアドレスは DuplicateEmail", async {
            let db = InMemoryDatabase::default();
            db.seed_account("a1", "taro@example.com", "x");
            let hasher = FakeHasher::default();
            let result = RegisterAccount {
                accounts: &db,
                hasher: &hasher,
            }
            .execute(command("a2", "taro@example.com"))
            .await;
            assert_eq!(result, Err(RegisterAccountError::DuplicateEmail));
        });
    });

    describe!("ログイン", {
        test!(
            "パスワードが一致すればアカウントを返す",
            async {
                let db = InMemoryDatabase::default();
                db.seed_account("a1", "taro@example.com", "secret");
                let hasher = FakeHasher::default();
                let account = AttemptLogin {
                    accounts: &db,
                    hasher: &hasher,
                }
                .execute(&Email::parse("taro@example.com").unwrap(), "secret".into())
                .await
                .unwrap();
                assert_eq!(account.id, AccountId::new("a1"));
            }
        );

        test!(
            "誤ったパスワードと未登録のメールは同じ InvalidCredentials で、どちらも検証を行う",
            async {
                let db = InMemoryDatabase::default();
                db.seed_account("a1", "taro@example.com", "secret");
                let hasher = FakeHasher::default();
                let login = AttemptLogin {
                    accounts: &db,
                    hasher: &hasher,
                };
                for email in ["taro@example.com", "nobody@example.com"] {
                    let result = login
                        .execute(&Email::parse(email).unwrap(), "wrong".into())
                        .await;
                    assert_eq!(result, Err(LoginError::InvalidCredentials), "{email}");
                }
                // 未登録でも検証して応答時間をそろえる
                assert_eq!(hasher.verify_calls.load(Ordering::SeqCst), 2);
            }
        );

        test!(
            "パスワードの検証自体が失敗したら認証失敗ではなく Internal",
            async {
                let db = InMemoryDatabase::default();
                db.seed_account("a1", "taro@example.com", "secret");
                let hasher = FakeHasher {
                    broken: true,
                    ..FakeHasher::default()
                };
                let result = AttemptLogin {
                    accounts: &db,
                    hasher: &hasher,
                }
                .execute(&Email::parse("taro@example.com").unwrap(), "secret".into())
                .await;
                assert_eq!(result, Err(LoginError::Internal));
            }
        );
    });

    describe!("アカウント取得", {
        test!("存在しないアカウントは AccountNotFound", async {
            let db = InMemoryDatabase::default();
            let result = GetAccount { accounts: &db }
                .execute(&AccountId::new("missing"))
                .await;
            assert_eq!(result, Err(GetAccountError::AccountNotFound));
        });
    });
});
