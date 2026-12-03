use laravel::model::{HasMany, model};
use laravel::time::Timestamp;

use crate::models::Comment;

#[model]
pub struct Post {
    pub id: u64,
    pub title: String,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub comments: HasMany<Comment>,
}
