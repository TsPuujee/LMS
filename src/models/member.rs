use laravel::db::{self, Condition};
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model, update};
use laravel::time::Timestamp;

use crate::models::Loan;
use crate::support::like_pattern;

/// A library reader. Members borrow books but never log in.
#[model]
pub struct Member {
    pub id: i64,
    pub member_no: Option<String>,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub note: Option<String>,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub loans: HasMany<Loan>,
    #[has_many(filter = Loan::returned_at.is_null())]
    pub open_loans: HasMany<Loan>,
}

impl Member {
    /// Name, card number, phone, or email.
    pub fn matching(term: &str) -> Condition {
        let pattern = like_pattern(term);

        db::raw!("members.name ILIKE {pattern}")
            | db::raw!("members.member_no ILIKE {pattern}")
            | db::raw!("members.phone ILIKE {pattern}")
            | db::raw!("members.email ILIKE {pattern}")
    }

    /// Give a member created without a card number one based on their ID.
    pub async fn number_if_missing(&mut self) -> laravel::Result<()> {
        if self.member_no.as_deref().unwrap_or("").is_empty() {
            let number = format!("M-{:05}", self.id);
            update!(self { member_no: number }).quietly().await?;
        }

        Ok(())
    }
}

#[factory(Member)]
pub struct MemberFactory;

impl MemberFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Member> {
        create!(Member {
            name: fake.name(),
            phone: format!("9{}", fake.number(1_000_000..=9_999_999)),
            is_active: true,
        })
    }

    pub fn inactive(self) -> Self {
        self.state(|member, _| member.is_active(false))
    }
}
