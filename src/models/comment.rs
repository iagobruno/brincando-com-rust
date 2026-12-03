use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::Post;

#[model]
pub struct Comment {
    pub id: u64,
    pub post_id: u64,
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub post: BelongsTo<Post>,
}
