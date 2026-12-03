use laravel::http::{Created, NoContent};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{Comment, Post};

#[laravel::input(fills = Post)]
#[validate(anyone)]
pub struct PostInput {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub body: String,
}

pub async fn index() -> laravel::Result<Json<Vec<Post>>> {
    let posts = Post::query()
        .order_by(Post::created_at.desc())
        .order_by(Post::id.desc())
        .with(Post::comments.query(|comments| comments.order_by(Comment::created_at.asc()).order_by(Comment::id.asc())))
        .get()
        .await?;

    Ok(Json(posts))
}

pub async fn show(mut post: Post) -> laravel::Result<Json<Post>> {
    post.load(
        Post::comments.query(|comments| comments.order_by(Comment::created_at.asc()).order_by(Comment::id.asc())),
    )
    .await?;

    Ok(Json(post))
}

pub async fn store(Valid(input): Valid<PostInput>) -> laravel::Result<Created<Post>> {
    Ok(Created(create!(Post { ..input }).await?))
}

pub async fn update_post(mut post: Post, Valid(input): Valid<PostInput>) -> laravel::Result<Json<Post>> {
    update!(post { ..input }).await?;
    Ok(Json(post))
}

pub async fn destroy(post: Post) -> laravel::Result<NoContent> {
    post.delete().await?;
    Ok(NoContent)
}
