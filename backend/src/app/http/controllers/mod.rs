//! コントローラー（Laravel の `app/Http/Controllers` 相当）。
//!
//! 1 アクション = 1 関数。処理は「FormRequest で検証（400）→ 認証（401）→ Policy で認可（403）
//! → Action（ユースケース）→ Resource で整形」の順に限る。
//! 現在時刻と ID はここで生成して Action に渡す（Action の中では作らない）。

pub mod auth_controller;
pub mod community_controller;
pub mod community_event_controller;
pub mod community_member_controller;
pub mod member_application_controller;
pub mod system_controller;

/// 新しいエンティティ ID（UUID v4）
fn new_id() -> String {
    uuid::Uuid::new_v4().to_string()
}
