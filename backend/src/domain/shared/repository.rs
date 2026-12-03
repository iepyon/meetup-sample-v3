/// リポジトリ（永続化ポート）の失敗。
///
/// ドメイン・アプリケーション層を sqlx から切り離すため、アダプタがドライバのエラーをこの型に変換する。
/// 詳細（SQL やクエリ引数）は持たない。ログはアダプタ側で種別だけを出す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepositoryError {
    /// 一意制約違反（同時実行で事前チェックをすり抜けた重複など）
    UniqueViolation,
    /// それ以外の失敗（接続・I/O など）。利用者には 500 として扱う
    Unavailable,
}
