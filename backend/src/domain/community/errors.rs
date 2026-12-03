/// メンバーシップの不変条件違反（集約内のルール）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MembershipError {
    /// オーナーは脱退できない
    OwnerCannotLeave,
    /// 既に ACTIVE のメンバーは承認できない
    AlreadyActive,
    /// オーナーは拒否できない
    CannotRejectOwner,
    /// 承認待ち（PENDING）以外は拒否できない
    NotPending,
}
