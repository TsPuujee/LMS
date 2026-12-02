use serde::Serialize;

use crate::models::Member;

/// A row on the members list. The member itself carries `open_loans_count`
/// (from `with_count`), and this adds how many of those loans are overdue.
#[derive(Clone, Debug, Serialize)]
pub struct MemberListItem {
    #[serde(flatten)]
    pub member: Member,
    pub overdue_loans_count: u64,
}

impl From<Member> for MemberListItem {
    /// Expects `with_count(Member::open_loans)` and an overdue-only
    /// `with_count(Member::loans.query(..))`.
    fn from(member: Member) -> Self {
        let overdue_loans_count = member.loans.count();

        Self {
            member,
            overdue_loans_count,
        }
    }
}
