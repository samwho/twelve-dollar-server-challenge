use std::time::Instant;

use laravel::prelude::*;
use serde::Serialize;
use serde_json::Value;

use crate::{
    auth::{AuthError, Author},
    db::{self, Like, Post},
};

pub fn routes(router: &mut Router) {
    router.get("/health", health);
    router.get("/feed", feed);
    router.get("/posts/{id}", show_post);
    router.post("/posts", create_post);
    router.post("/posts/{id}/like", like_post);
    router.fallback(async || ApiError::new(StatusCode::NOT_FOUND, "not found"));
}

#[derive(Serialize)]
struct FeedBody {
    posts: Vec<Post>,
}

#[derive(Serialize)]
struct PostBody {
    post: Post,
}

#[derive(Serialize)]
struct LikeBody {
    liked: bool,
    already_liked: bool,
    post_id: i64,
}

#[derive(Serialize)]
struct HealthBody {
    status: &'static str,
    db: &'static str,
    uptime_s: u64,
}

#[derive(Serialize)]
struct DegradedBody {
    status: &'static str,
    db: &'static str,
    error: &'static str,
}

async fn health(started: Inject<Instant>) -> Response {
    match db::ping().await {
        Ok(()) => Json(HealthBody {
            status: "ok",
            db: "ok",
            uptime_s: started.elapsed().as_secs(),
        })
        .into_response(),
        Err(_) => (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(DegradedBody {
                status: "degraded",
                db: "unreachable",
                error: "database check failed",
            }),
        )
            .into_response(),
    }
}

async fn feed() -> Result<Json<FeedBody>, ApiError> {
    Ok(Json(FeedBody {
        posts: db::feed().await?,
    }))
}

async fn show_post(Params(id): Params<String>) -> Result<Json<PostBody>, ApiError> {
    let post = db::post(post_id(&id)?)
        .await?
        .ok_or(ApiError::POST_NOT_FOUND)?;
    Ok(Json(PostBody { post }))
}

async fn create_post(
    author: Author,
    payload: Result<Json<Value>, laravel::Error>,
) -> Result<(StatusCode, Json<PostBody>), ApiError> {
    let Json(payload) = payload.map_err(|_| ApiError::MALFORMED_JSON)?;
    let body = payload
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();

    if body.is_empty() {
        return Err(ApiError::new(StatusCode::BAD_REQUEST, "body is required"));
    }
    if body.chars().count() > 500 {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "body must be at most 500 characters",
        ));
    }

    let post = db::create(author.id, author.username, body.to_owned()).await?;
    Ok((StatusCode::CREATED, Json(PostBody { post })))
}

async fn like_post(
    author: Author,
    Params(id): Params<String>,
) -> Result<(StatusCode, Json<LikeBody>), ApiError> {
    let post_id = post_id(&id)?;
    let (status, already_liked) = match db::like(author.id, post_id).await? {
        Like::Created => (StatusCode::CREATED, false),
        Like::AlreadyLiked => (StatusCode::OK, true),
        Like::PostNotFound => return Err(ApiError::POST_NOT_FOUND),
    };
    Ok((
        status,
        Json(LikeBody {
            liked: true,
            already_liked,
            post_id,
        }),
    ))
}

pub(crate) fn positive_id(value: &str) -> Option<i64> {
    if !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok().filter(|&id| id > 0)
}

fn post_id(id: &str) -> Result<i64, ApiError> {
    positive_id(id).ok_or(ApiError::new(StatusCode::BAD_REQUEST, "invalid post id"))
}

pub(crate) struct ApiError(StatusCode, &'static str);

impl ApiError {
    const POST_NOT_FOUND: Self = Self::new(StatusCode::NOT_FOUND, "post not found");
    const MALFORMED_JSON: Self = Self::new(StatusCode::BAD_REQUEST, "malformed JSON body");

    const fn new(status: StatusCode, message: &'static str) -> Self {
        Self(status, message)
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(ErrorBody { error: self.1 })).into_response()
    }
}

impl From<AuthError> for ApiError {
    fn from(error: AuthError) -> Self {
        let message = match error {
            AuthError::MissingBearer => "missing bearer token",
            AuthError::InvalidToken => "invalid or expired token",
            AuthError::InvalidPayload => "invalid token payload",
        };
        Self::new(StatusCode::UNAUTHORIZED, message)
    }
}

impl From<laravel::Error> for ApiError {
    fn from(error: laravel::Error) -> Self {
        laravel::report(error);
        Self::new(StatusCode::INTERNAL_SERVER_ERROR, "internal server error")
    }
}
