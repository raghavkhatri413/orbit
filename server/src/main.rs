use axum::{routing::get, Router};

#[tokio::main]
async fn main() {
    let app = Router::new().route("/health", get(|| async { "ok" }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("port 3000 is busy");

    println!("listening on http://127.0.0.1:3000");
    axum::serve(listener, app).await.expect("server failed");
}