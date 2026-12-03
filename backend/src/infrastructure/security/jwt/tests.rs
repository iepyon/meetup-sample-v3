//! `infrastructure/security/jwt.rs` の単体テスト

use super::*;
use meetup_test_macros::describe;

const KEY: &str = "unit-test-signing-key-0123456789abcdef";

fn guard() -> JwtGuard {
    JwtGuard::new(KEY)
}

fn encode_claims(claims: &serde_json::Value, alg: Algorithm, key: &str) -> String {
    encode(
        &Header::new(alg),
        claims,
        &EncodingKey::from_secret(key.as_bytes()),
    )
    .unwrap()
}

describe!("JWT ガード", {
    test!(
        "発行したトークンからアカウント ID を取り出せる",
        {
            let token = guard().issue(&AccountId::new("acc-1")).unwrap();
            assert_eq!(guard().verify(&token), Some(AccountId::new("acc-1")));
        }
    );

    test!("期限切れのトークンは無効", {
        let past = now_seconds() - 10;
        let token = encode_claims(
            &serde_json::json!({ "accountId": "a", "iat": past - 100, "exp": past }),
            Algorithm::HS256,
            KEY,
        );
        assert!(guard().verify(&token).is_none());
    });

    test!("別の鍵で署名されたトークンは無効", {
        let token = JwtGuard::new("another-signing-key-0123456789abcdef")
            .issue(&AccountId::new("a"))
            .unwrap();
        assert!(guard().verify(&token).is_none());
    });

    test!("alg 違いのトークンは無効", {
        let exp = now_seconds() + 1000;
        let token = encode_claims(
            &serde_json::json!({ "accountId": "a", "iat": 0, "exp": exp }),
            Algorithm::HS384,
            KEY,
        );
        assert!(guard().verify(&token).is_none());
    });

    test!(
        "account_id が無い、または数値のトークンは無効",
        {
            let exp = now_seconds() + 1000;
            for claims in [
                serde_json::json!({ "iat": 0, "exp": exp }),
                serde_json::json!({ "accountId": 1, "iat": 0, "exp": exp }),
            ] {
                let token = encode_claims(&claims, Algorithm::HS256, KEY);
                assert!(guard().verify(&token).is_none());
            }
        }
    );
});
