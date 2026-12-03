//! ドメインのポートのインメモリ実装（テストダブル）。
//! 1 つの `InMemoryDatabase` が全リポジトリを実装し、DB の一意制約も再現する。
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::{DateTime, Utc};
use meetup_backend::domain::account::{
    Account, AccountId, AccountRepository, Email, NewAccount, PasswordHashError, PasswordHasher,
};
use meetup_backend::domain::community::{
    Community, CommunityFilter, CommunityId, CommunityMember, CommunityMemberRepository,
    CommunityRepository, MemberId, MemberListing, MemberRole, MemberStatus,
};
use meetup_backend::domain::event::{Event, EventRepository, EventStatus};
use meetup_backend::domain::shared::{Page, Paginated, RepositoryError};

#[derive(Default)]
pub struct InMemoryDatabase {
    pub accounts: Mutex<Vec<Account>>,
    pub communities: Mutex<Vec<Community>>,
    pub members: Mutex<Vec<CommunityMember>>,
    pub events: Mutex<Vec<Event>>,
}

fn paginate<T: Clone>(items: Vec<T>, page: Page) -> Paginated<T> {
    let total = items.len() as i64;
    let items = items
        .into_iter()
        .skip(page.offset as usize)
        .take(page.limit as usize)
        .collect();
    Paginated::new(items, total)
}

impl InMemoryDatabase {
    pub fn now() -> DateTime<Utc> {
        Utc::now()
    }

    /// アカウントを直接登録する（ハッシュは `FakeHasher` と同じ形式）
    pub fn seed_account(&self, id: &str, email: &str, password: &str) -> Account {
        let account = Account::register(NewAccount {
            id: AccountId::new(id),
            name: id.to_string(),
            email: Email::parse(email).unwrap(),
            password_hash: format!("hashed:{password}"),
            created_at: Self::now(),
        });
        self.accounts.lock().unwrap().push(account.clone());
        account
    }

    pub fn seed_member(&self, member: CommunityMember) {
        self.members.lock().unwrap().push(member);
    }

    pub fn member_count(&self) -> usize {
        self.members.lock().unwrap().len()
    }
}

impl AccountRepository for InMemoryDatabase {
    async fn find_by_id(&self, id: &AccountId) -> Result<Option<Account>, RepositoryError> {
        Ok(self
            .accounts
            .lock()
            .unwrap()
            .iter()
            .find(|a| a.id == *id)
            .cloned())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<Account>, RepositoryError> {
        Ok(self
            .accounts
            .lock()
            .unwrap()
            .iter()
            .find(|a| a.email == *email)
            .cloned())
    }

    async fn save(&self, account: &Account) -> Result<(), RepositoryError> {
        let mut accounts = self.accounts.lock().unwrap();
        if accounts
            .iter()
            .any(|a| a.email == account.email && a.id != account.id)
        {
            return Err(RepositoryError::UniqueViolation);
        }
        accounts.retain(|a| a.id != account.id);
        accounts.push(account.clone());
        Ok(())
    }
}

impl CommunityRepository for InMemoryDatabase {
    async fn find_by_id(&self, id: &CommunityId) -> Result<Option<Community>, RepositoryError> {
        Ok(self
            .communities
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.id == *id)
            .cloned())
    }

    async fn find_by_name(&self, name: &str) -> Result<Option<Community>, RepositoryError> {
        Ok(self
            .communities
            .lock()
            .unwrap()
            .iter()
            .find(|c| c.name == name)
            .cloned())
    }

    async fn save_with_owner(
        &self,
        community: &Community,
        owner: &CommunityMember,
    ) -> Result<(), RepositoryError> {
        let mut communities = self.communities.lock().unwrap();
        if communities.iter().any(|c| c.name == community.name) {
            return Err(RepositoryError::UniqueViolation);
        }
        communities.push(community.clone());
        self.members.lock().unwrap().push(owner.clone());
        Ok(())
    }

    async fn paginate(
        &self,
        filter: &CommunityFilter,
        page: Page,
    ) -> Result<Paginated<Community>, RepositoryError> {
        let members = self.members.lock().unwrap().clone();
        let matches: Vec<Community> = self
            .communities
            .lock()
            .unwrap()
            .iter()
            .filter(|c| filter.category.is_none_or(|v| c.category == v))
            .filter(|c| filter.visibility.is_none_or(|v| c.visibility == v))
            .filter(|c| {
                filter.member_account_id.as_ref().is_none_or(|account| {
                    members.iter().any(|m| {
                        m.community_id == c.id && m.account_id == *account && m.is_active()
                    })
                })
            })
            .cloned()
            .collect();
        Ok(paginate(matches, page))
    }

    async fn count_owned_by(&self, account_id: &AccountId) -> Result<i64, RepositoryError> {
        let members = self.members.lock().unwrap();
        Ok(members
            .iter()
            .filter(|m| m.account_id == *account_id && m.role == MemberRole::Owner)
            .count() as i64)
    }
}

impl CommunityMemberRepository for InMemoryDatabase {
    async fn find_by_id(&self, id: &MemberId) -> Result<Option<CommunityMember>, RepositoryError> {
        Ok(self
            .members
            .lock()
            .unwrap()
            .iter()
            .find(|m| m.id == *id)
            .cloned())
    }

    async fn find_membership(
        &self,
        community_id: &CommunityId,
        account_id: &AccountId,
    ) -> Result<Option<CommunityMember>, RepositoryError> {
        let members = self.members.lock().unwrap();
        Ok(members
            .iter()
            .find(|m| m.community_id == *community_id && m.account_id == *account_id)
            .cloned())
    }

    async fn save(&self, member: &CommunityMember) -> Result<(), RepositoryError> {
        let mut members = self.members.lock().unwrap();
        let duplicate = members.iter().any(|m| {
            m.id != member.id
                && m.community_id == member.community_id
                && m.account_id == member.account_id
        });
        if duplicate {
            return Err(RepositoryError::UniqueViolation);
        }
        members.retain(|m| m.id != member.id);
        members.push(member.clone());
        Ok(())
    }

    async fn delete(&self, id: &MemberId) -> Result<(), RepositoryError> {
        self.members.lock().unwrap().retain(|m| m.id != *id);
        Ok(())
    }

    async fn paginate_listings(
        &self,
        community_id: &CommunityId,
        include_pending: bool,
        page: Page,
    ) -> Result<Paginated<MemberListing>, RepositoryError> {
        let accounts = self.accounts.lock().unwrap().clone();
        let mut listings: Vec<MemberListing> = self
            .members
            .lock()
            .unwrap()
            .iter()
            .filter(|m| m.community_id == *community_id)
            .filter(|m| include_pending || m.status == MemberStatus::Active)
            .map(|m| MemberListing {
                id: m.id.clone(),
                community_id: m.community_id.clone(),
                account_id: m.account_id.clone(),
                account_name: accounts
                    .iter()
                    .find(|a| a.id == m.account_id)
                    .map_or_else(String::new, |a| a.name.clone()),
                role: m.role,
                status: m.status,
                created_at: m.created_at,
            })
            .collect();
        // PENDING を先頭に（同じ状態の中は作成順）
        listings.sort_by_key(|l| (l.status == MemberStatus::Active, l.created_at));
        Ok(paginate(listings, page))
    }
}

impl EventRepository for InMemoryDatabase {
    async fn save(&self, event: &Event) -> Result<(), RepositoryError> {
        let mut events = self.events.lock().unwrap();
        events.retain(|e| e.id != event.id);
        events.push(event.clone());
        Ok(())
    }

    async fn paginate_for_community(
        &self,
        community_id: &CommunityId,
        viewer: Option<&AccountId>,
        page: Page,
    ) -> Result<Paginated<Event>, RepositoryError> {
        let mut events: Vec<Event> = self
            .events
            .lock()
            .unwrap()
            .iter()
            .filter(|e| e.community_id == *community_id)
            .filter(|e| e.status != EventStatus::Draft || Some(&e.created_by) == viewer)
            .cloned()
            .collect();
        events.sort_by_key(|e| e.starts_at);
        Ok(paginate(events, page))
    }
}

/// `hashed:<平文>` を返すハッシャー。検証の呼び出し回数を数える（未登録でも検証することの確認用）
#[derive(Default)]
pub struct FakeHasher {
    pub verify_calls: AtomicUsize,
    /// true なら検証そのものが失敗する（ブロッキングタスクの異常終了などを再現する）
    pub broken: bool,
}

impl PasswordHasher for FakeHasher {
    async fn hash(&self, plain: String) -> Result<String, PasswordHashError> {
        Ok(format!("hashed:{plain}"))
    }

    async fn verify(&self, plain: String, hash: Option<String>) -> Result<bool, PasswordHashError> {
        self.verify_calls.fetch_add(1, Ordering::SeqCst);
        if self.broken {
            return Err(PasswordHashError);
        }
        Ok(hash.is_some_and(|h| h == format!("hashed:{plain}")))
    }
}
