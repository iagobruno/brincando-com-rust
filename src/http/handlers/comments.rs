use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Comment, Post};

#[laravel::input(fills = Comment)]
#[validate(anyone)]
pub struct CommentInput {
    #[validate(required)]
    pub body: String,
}

pub async fn store(post: Post, Valid(input): Valid<CommentInput>) -> laravel::Result<Created<Comment>> {
    let comment = create!(Comment {
        post_id: post.id,
        body: input.body,
    })
    .await?;

    Ok(Created(comment))
}

pub async fn update(
    post: Post,
    mut comment: Comment,
    Valid(input): Valid<CommentInput>,
) -> laravel::Result<Json<Comment>> {
    ensure_comment_belongs_to_post(&post, &comment)?;
    update!(comment { body: input.body }).await?;
    Ok(Json(comment))
}

pub async fn destroy(post: Post, comment: Comment) -> laravel::Result<NoContent> {
    ensure_comment_belongs_to_post(&post, &comment)?;
    comment.delete().await?;
    Ok(NoContent)
}

fn ensure_comment_belongs_to_post(post: &Post, comment: &Comment) -> laravel::Result<()> {
    if post.id != comment.post_id {
        laravel::abort!(404)
    } else {
        Ok(())
    }
}
