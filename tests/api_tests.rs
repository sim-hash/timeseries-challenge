use axum::{
    body::Body,
    http::{Request, StatusCode},
    routing::get,
    Router,
};
use diesel::r2d2::{ConnectionManager, Pool};
use diesel::PgConnection;
use http_body_util::BodyExt;
use tower::ServiceExt;

use take_home_challenge::handlers::{get_query_history, query_timeseries};

fn setup_test_pool() -> Pool<ConnectionManager<PgConnection>> {
    dotenvy::dotenv().ok();
    let database_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let manager = ConnectionManager::<PgConnection>::new(database_url);
    Pool::builder()
        .build(manager)
        .expect("Failed to open connection pool")
}

fn create_app(pool: Pool<ConnectionManager<PgConnection>>) -> Router {
    Router::new()
        .route("/timeseries", get(query_timeseries))
        .route("/history", get(get_query_history))
        .with_state(pool)
}

#[tokio::test]
async fn test_timeseries_returns_data() {
    let pool = setup_test_pool();
    let app = create_app(pool);

    let response = app
        .oneshot(Request::builder().uri("/timeseries").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json.is_array());
}

#[tokio::test]
async fn test_timeseries_with_monthly_aggregation() {
    let pool = setup_test_pool();
    let app = create_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/timeseries?aggregation=Monthly")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json.is_array());
    if let Some(first) = json.as_array().and_then(|a| a.first()) {
        assert!(first.get("period").is_some());
        assert!(first.get("total_kwh").is_some());
    }
}

#[tokio::test]
async fn test_timeseries_with_date_filter() {
    let pool = setup_test_pool();
    let app = create_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/timeseries?start_date=2025-01-01&end_date=2025-01-31")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json.is_array());
}

#[tokio::test]
async fn test_timeseries_with_aggregation_and_date_filter() {
    let pool = setup_test_pool();
    let app = create_app(pool);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/timeseries?aggregation=DayOfMonth&start_date=2025-01-01&end_date=2025-01-07")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json.is_array());
    let arr = json.as_array().unwrap();
    assert!(arr.len() <= 7);
}

#[tokio::test]
async fn test_history_endpoint() {
    let pool = setup_test_pool();
    let app = create_app(pool);

    let response = app
        .oneshot(Request::builder().uri("/history").body(Body::empty()).unwrap())
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();

    assert!(json.is_array());
    let arr = json.as_array().unwrap();
    assert!(arr.len() <= 10);
}
