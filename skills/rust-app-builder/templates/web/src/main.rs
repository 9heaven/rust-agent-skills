use axum::{Json, Router, extract::Path, http::StatusCode, routing::get};
use serde::Serialize;

#[derive(Serialize)]
struct Item {
    id: u32,
}

async fn item(Path(id): Path<u32>) -> Result<Json<Item>, StatusCode> {
    if id == 0 {
        Err(StatusCode::NOT_FOUND)
    } else {
        Ok(Json(Item { id }))
    }
}

fn app() -> Router {
    Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/items/{id}", get(item))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app())
        .with_graceful_shutdown(async { _ = tokio::signal::ctrl_c().await })
        .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{body::Body, http::Request};
    use tower::ServiceExt;

    #[tokio::test]
    async fn unknown_item_is_404() {
        let request = Request::get("/items/0").body(Body::empty()).unwrap();
        assert_eq!(
            app().oneshot(request).await.unwrap().status(),
            StatusCode::NOT_FOUND
        );
    }
}
