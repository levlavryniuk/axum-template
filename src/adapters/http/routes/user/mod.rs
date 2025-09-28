mod dto;
use std::sync::Arc;

use axum::{Json, Router, extract::State, http::StatusCode, response::IntoResponse, routing::post};
use tracing::{info, instrument};

use crate::{
    adapters::http::app_state::AppState, app_error::AppResult, services::user::UserService,
};

pub fn router() -> Router<AppState> {
    Router::new().route("/register", post(register))
}

/// Creates a new user based on the submitted credentials.
#[instrument(skip(user_service))]
async fn register(
    State(user_service): State<Arc<UserService>>,
    Json(payload): Json<dto::RegisterPayload>,
) -> AppResult<impl IntoResponse> {
    info!("Register user called");
    user_service
        .add(&payload.username, &payload.email, &payload.password)
        .await?;

    Ok((
        StatusCode::CREATED,
        Json(dto::RegisterResponse { success: true }),
    ))
}
