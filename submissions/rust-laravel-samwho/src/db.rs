use laravel::{OrAbort, db};
use serde::Serialize;

// Field order is part of the API contract.
#[derive(Serialize, db::FromRow)]
pub struct Post {
    pub id: i64,
    pub body: String,
    pub created_at: String,
    pub author: String,
    pub like_count: i64,
}

pub enum Like {
    Created,
    AlreadyLiked,
    PostNotFound,
}

pub async fn ping() -> laravel::Result<()> {
    db::query!("SELECT 1").scalar::<i64>().await?;
    Ok(())
}

pub async fn feed() -> laravel::Result<Vec<Post>> {
    db::query!(
        "SELECT p.id, p.body, p.created_at, u.username AS author,
                (SELECT count(*) FROM likes l WHERE l.post_id = p.id) AS like_count
           FROM posts p JOIN users u ON u.id = p.user_id
          ORDER BY p.created_at DESC, p.id DESC LIMIT 20"
    )
    .select_as()
    .await
}

pub async fn post(id: i64) -> laravel::Result<Option<Post>> {
    // Keep the primary-key lookup without a STAT4 replan for every bound ID.
    db::query!(
        "SELECT p.id, p.body, p.created_at, u.username AS author,
                (SELECT count(*) FROM likes l WHERE l.post_id = p.id) AS like_count
           FROM posts p JOIN users u ON u.id = p.user_id
          WHERE p.id = CAST({id} AS INTEGER)"
    )
    .select_one_as()
    .await
}

pub async fn create(user_id: i64, author: String, body: String) -> laravel::Result<Post> {
    // Laravel's insert_returning drains the statement to completion, including
    // the implicit commit; merely receiving the first RETURNING row would not suffice.
    let (id, created_at): (i64, String) = db::query!(
        "INSERT INTO posts (user_id, body) VALUES ({user_id}, {body}) RETURNING id, created_at"
    )
    .insert_returning_as()
    .await?
    .or_abort(500)?;
    Ok(Post {
        id,
        body,
        created_at,
        author,
        like_count: 0,
    })
}

pub async fn like(user_id: i64, post_id: i64) -> laravel::Result<Like> {
    let result = db::query!(
        "INSERT INTO likes (user_id, post_id) VALUES ({user_id}, {post_id})
         ON CONFLICT (user_id, post_id) DO NOTHING"
    )
    .insert()
    .await;
    match result {
        Ok(r) if r.rows_affected() == 1 => Ok(Like::Created),
        Ok(_) => Ok(Like::AlreadyLiked),
        Err(e) if db::is_foreign_key_violation(&e) => {
            let exists = db::query!("SELECT EXISTS(SELECT 1 FROM posts WHERE id = {post_id})")
                .scalar::<bool>()
                .await?;
            if exists == Some(false) {
                Ok(Like::PostNotFound)
            } else {
                Err(e)
            }
        }
        Err(e) => Err(e),
    }
}
