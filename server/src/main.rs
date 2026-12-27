use axum::{extract::State, http::StatusCode, routing::get, Router};
use sqlx::{postgres::PgPoolOptions, PgPool};

async fn db_health(State(db): State<PgPool>) -> (StatusCode, &'static str) {
    match sqlx::query("SELECT 1").execute(&db).await {
        Ok(_) => (StatusCode::OK, "db ok"),
        Err(_) => (StatusCode::SERVICE_UNAVAILABLE, "db down"),
    }
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    let url = std::env::var("DATABASE_URL").expect("DATABASE_URL not set");
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&url)
        .await
        .expect("could not connect to database");

    sqlx::migrate!()
        .run(&db)
        .await
        .expect("migration failed");

    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .route("/health/db", get(db_health))
        .with_state(db);

    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".into());
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("could not bind port");

    println!("listening on port {port}");
    axum::serve(listener, app).await.expect("server failed");
}