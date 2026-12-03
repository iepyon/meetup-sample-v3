/// HS256 の署名鍵として受け付ける最小バイト数（総当たりで鍵を推測されないよう 256 bit 以上）
pub const JWT_SECRET_MIN_BYTES: usize = 32;

/// 認証の設定
#[derive(Clone)]
pub struct AuthConfig {
    pub jwt_secret: String,
}

impl std::fmt::Debug for AuthConfig {
    // 署名鍵をログやパニックメッセージに出さない
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AuthConfig")
            .field("jwt_secret", &"<redacted>")
            .finish()
    }
}

impl AuthConfig {
    pub(super) fn from_lookup(env: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        validate_jwt_secret(env("JWT_SECRET").as_deref()).map(|jwt_secret| Self { jwt_secret })
    }
}

/// `JWT_SECRET` を検証する。未設定・空白のみ・短すぎる値は起動を拒否する
/// （既知の既定値や推測しやすい値で動かさない。既定値へのフォールバックは置かない）。
pub fn validate_jwt_secret(value: Option<&str>) -> Result<String, String> {
    let Some(secret) = value.filter(|v| !v.trim().is_empty()) else {
        return Err("JWT_SECRET 環境変数が未設定です。32 バイト以上のランダム値を設定してください（例: openssl rand -hex 32）。".into());
    };
    if secret.len() < JWT_SECRET_MIN_BYTES {
        return Err(format!(
            "JWT_SECRET が {JWT_SECRET_MIN_BYTES} バイト未満です。32 バイト以上のランダム値を設定してください（例: openssl rand -hex 32）。"
        ));
    }
    Ok(secret.to_string())
}

#[cfg(test)]
mod tests {
    use super::validate_jwt_secret;
    use meetup_test_macros::describe;

    describe!("認証の設定", {
        test!(
            "JWT_SECRET は未設定と 32 バイト未満を拒否する",
            {
                assert!(validate_jwt_secret(None).is_err());
                assert!(validate_jwt_secret(Some("   ")).is_err());
                assert!(validate_jwt_secret(Some(&"a".repeat(31))).is_err());
                assert_eq!(
                    validate_jwt_secret(Some(&"a".repeat(32))).unwrap(),
                    "a".repeat(32)
                );
            }
        );
    });
}
