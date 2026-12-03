use std::future::Future;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PasswordHashError;

/// パスワードハッシュのポート（Laravel の `Hash` ファサード相当）。実装は `infrastructure::security`。
pub trait PasswordHasher: Send + Sync {
    fn hash(&self, plain: String)
    -> impl Future<Output = Result<String, PasswordHashError>> + Send;

    /// `hash` が `None`（該当アカウントなし）でも同じ計算量の検証を行い、
    /// 応答時間からメールアドレスの登録有無を推測されないようにする（常に `Ok(false)`）。
    /// 検証そのものを実行できなかった場合だけ `Err`（認証失敗と区別して 500 にする）。
    fn verify(
        &self,
        plain: String,
        hash: Option<String>,
    ) -> impl Future<Output = Result<bool, PasswordHashError>> + Send;
}
