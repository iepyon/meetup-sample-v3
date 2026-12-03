use chrono::{DateTime, Utc};

use super::{CommunityId, MemberId};
use crate::domain::account::AccountId;

/// Community コンテキストのドメインイベント
#[derive(Debug, Clone, PartialEq)]
pub enum CommunityDomainEvent {
    CommunityCreated {
        community_id: CommunityId,
        account_id: AccountId,
        name: String,
        occurred_at: DateTime<Utc>,
    },
    MemberJoined(MembershipChanged),
    MemberApplicationSubmitted(MembershipChanged),
    MemberLeft(MembershipChanged),
    MemberApproved(MembershipChanged),
    MemberRejected(MembershipChanged),
}

/// メンバーシップ系イベントの共通ペイロード
#[derive(Debug, Clone, PartialEq)]
pub struct MembershipChanged {
    pub community_id: CommunityId,
    pub account_id: AccountId,
    pub member_id: MemberId,
    pub occurred_at: DateTime<Utc>,
}

impl MembershipChanged {
    pub fn of(member: &super::CommunityMember, occurred_at: DateTime<Utc>) -> Self {
        Self {
            community_id: member.community_id.clone(),
            account_id: member.account_id.clone(),
            member_id: member.id.clone(),
            occurred_at,
        }
    }
}
