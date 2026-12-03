/// 日程の不変条件違反
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventScheduleError {
    /// 開始日時が現在以前
    StartsInPast,
    /// 終了日時が開始日時以前
    EndsBeforeStart,
}
