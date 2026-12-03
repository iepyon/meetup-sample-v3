use serde_json::{Value, json};

use super::test_case::TestCase;

/// 登録済みユーザー（API で登録し、発行されたトークンを持つ）
#[derive(Debug, Clone)]
pub struct User {
    pub id: String,
    pub name: String,
    pub email: String,
    pub token: String,
}

/// 新規登録に使う既定のパスワード（8 文字以上）
pub const PASSWORD: &str = "pass1234";

impl TestCase {
    /// ユーザーを登録する（Laravel の `User::factory()->create()` 相当）。メールは `{name}@example.com`
    pub async fn create_user(&self, name: &str) -> User {
        let email = format!("{name}@example.com");
        let res = self
            .post_json(
                "/auth/register",
                json!({ "name": name, "email": email, "password": PASSWORD }),
            )
            .await;
        res.assert_created();
        User {
            id: res.string("account.id"),
            name: name.to_string(),
            email,
            token: res.string("token"),
        }
    }

    /// コミュニティのファクトリ（既定: TECH・PUBLIC）
    pub fn community(&self, name: &str) -> CommunityFactory<'_> {
        CommunityFactory {
            case: self,
            name: name.to_string(),
            category: "TECH",
            visibility: "PUBLIC",
        }
    }

    /// 参加（自分で参加申請）し、メンバー ID を返す
    pub async fn join(&self, user: &User, community_id: &str) -> String {
        let res = self
            .acting_as(user)
            .post(&format!("/communities/{community_id}/members"))
            .await;
        res.assert_created();
        res.string("id")
    }

    /// メンバーのロールと状態を DB で直接変える（ロールを付与する API は無いため）
    pub async fn update_member(&self, member_id: &str, role: &str, status: &str) {
        sqlx::query("UPDATE community_members SET role = ?, status = ? WHERE id = ?")
            .bind(role)
            .bind(status)
            .bind(member_id)
            .execute(self.pool())
            .await
            .expect("update member");
    }

    /// メンバーを ACTIVE な ADMIN にする
    pub async fn promote_to_admin(&self, member_id: &str) {
        self.update_member(member_id, "ADMIN", "ACTIVE").await;
    }
}

/// コミュニティのファクトリ（Laravel の `Community::factory()->private()->create()` 相当）
pub struct CommunityFactory<'a> {
    case: &'a TestCase,
    name: String,
    category: &'static str,
    visibility: &'static str,
}

impl CommunityFactory<'_> {
    pub fn private(mut self) -> Self {
        self.visibility = "PRIVATE";
        self
    }

    pub fn category(mut self, category: &'static str) -> Self {
        self.category = category;
        self
    }

    /// `owner` が API で作成し、コミュニティ ID を返す
    pub async fn create(self, owner: &User) -> String {
        let res = self
            .case
            .acting_as(owner)
            .post_json(
                "/communities",
                json!({
                    "name": self.name,
                    "description": "説明",
                    "category": self.category,
                    "visibility": self.visibility,
                }),
            )
            .await;
        res.assert_created();
        res.string("community.id")
    }
}

/// 現在時刻から開始・終了を時間単位でずらしたイベント作成ボディ
pub fn event_payload(starts_in_hours: i64, ends_in_hours: i64) -> Value {
    let now = chrono::Utc::now();
    json!({
        "title": "もくもく会",
        "description": "説明",
        "startsAt": (now + chrono::Duration::hours(starts_in_hours)).to_rfc3339(),
        "endsAt": (now + chrono::Duration::hours(ends_in_hours)).to_rfc3339(),
        "format": "ONLINE",
        "capacity": 50,
    })
}
