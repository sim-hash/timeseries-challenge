use axum::{routing::get, Router};
use diesel::r2d2::ConnectionManager;
use diesel::PgConnection;
use take_home_challenge::handlers::{get_query_history, query_timeseries};
use take_home_challenge::excel_loader;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("Missing DATABASE_URL");
    let manager = ConnectionManager::<PgConnection>::new(database_url);
    let pool = diesel::r2d2::Pool::builder().build(manager).expect("Failed to create database pool");

    let excel_path = "Test January2025-December2025-hourly-example.xlsx";
    {
        let mut conn = pool.get().expect("Failed to open DB connection");
        excel_loader::load_data_if_empty(&mut conn, excel_path)?;
    }

    let app = Router::new()
        .route("/timeseries", get(query_timeseries))
        .route("/history", get(get_query_history))
        .with_state(pool);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await?;
    println!("Server listening on http://{}", listener.local_addr()?);

    axum::serve(listener, app).await?;
    Ok(())
}
