use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Book;

#[model(table = "categories")]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub description: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub books: HasMany<Book>,
}

#[factory(Category)]
pub struct CategoryFactory;

impl CategoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
        create!(Category {
            name: fake.unique().alphanumeric(12),
        })
    }
}
