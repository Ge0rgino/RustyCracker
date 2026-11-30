use super::dto::{CreateTaskRequest, CreateTaskResponse};
use axum::{Json, Router, routing::post};

pub async fn create_task(Json(payload): Json<CreateTaskRequest>) -> Json<CreateTaskResponse> {
    let create_task_response = CreateTaskResponse {
        status: "accepted".to_string(),
        text: payload.text,
    };

    Json(create_task_response)
}

pub fn router() -> Router {
    Router::new().route("/post", post(create_task))
}