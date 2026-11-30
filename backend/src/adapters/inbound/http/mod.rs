pub mod health;
pub mod handlers;
pub mod dto;

use axum::Router;

pub fn router() -> Router {
    Router::new()
        .merge(health::router())
        .merge(handlers::router())
}
