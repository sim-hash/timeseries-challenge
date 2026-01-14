use axum::{extract::{State, Query}, Json, response::IntoResponse, http::StatusCode};
use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use diesel::prelude::*;
use diesel::r2d2::PooledConnection;
use diesel::sql_query;
use diesel::sql_types::Timestamptz;
use uuid::Uuid;
use crate::db::DbPool;
use crate::models::{TimeseriesData, QueryParams, QueryHistory, AggregatedData, AggregationType, NewQueryHistory};
use crate::schema::{timeseries_data, query_history};

fn get_conn(pool: &DbPool) -> Result<PooledConnection<diesel::r2d2::ConnectionManager<diesel::PgConnection>>, (StatusCode, String)> {
    pool.get().map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("DB error: {}", e)))
}

fn parse_date(date_str: &Option<String>, end_of_day: bool) -> Option<DateTime<Utc>> {
    let s = date_str.as_ref()?;
    let date = NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()?;
    let time = if end_of_day {
        date.and_hms_opt(23, 59, 59)?
    } else {
        date.and_hms_opt(0, 0, 0)?
    };
    Some(Utc.from_utc_datetime(&time))
}

fn build_aggregation_query(trunc: &str, fmt: &str, start: Option<DateTime<Utc>>, end: Option<DateTime<Utc>>) -> (String, Option<DateTime<Utc>>, Option<DateTime<Utc>>) {
    let base = format!(
        "SELECT TO_CHAR(DATE_TRUNC('{}', timestamp), '{}') as period, SUM(quantity_kwh) as total_kwh FROM timeseries_data",
        trunc, fmt
    );

    let (where_clause, p1, p2) = match (start, end) {
        (Some(s), Some(e)) => (" WHERE timestamp >= $1 AND timestamp <= $2".to_string(), Some(s), Some(e)),
        (Some(s), None) => (" WHERE timestamp >= $1".to_string(), Some(s), None),
        (None, Some(e)) => (" WHERE timestamp <= $1".to_string(), Some(e), None),
        (None, None) => (String::new(), None, None),
    };

    let sql = format!("{}{} GROUP BY DATE_TRUNC('{}', timestamp) ORDER BY DATE_TRUNC('{}', timestamp)", base, where_clause, trunc, trunc);
    (sql, p1, p2)
}

pub async fn get_query_history(
    State(pool): State<DbPool>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let mut conn = get_conn(&pool)?;

    let results = query_history::table
        .select((
            query_history::aggregation_type,
            query_history::start_date,
            query_history::end_date,
            query_history::created_at,
        ))
        .order(query_history::created_at.desc())
        .limit(10)
        .load::<QueryHistory>(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Query error: {}", e)))?;

    Ok(Json(results))
}

pub async fn query_timeseries(
    State(pool): State<DbPool>,
    Query(params): Query<QueryParams>,
) -> Result<impl IntoResponse, (StatusCode, String)> {
    let mut conn = get_conn(&pool)?;

    let start = parse_date(&params.start_date, false);
    let end = parse_date(&params.end_date, true);

    if let Some(agg_type) = params.aggregation {
        let (trunc, fmt) = match agg_type {
            AggregationType::Hourly => ("hour", "YYYY-MM-DD HH24:00"),
            AggregationType::DayOfMonth => ("day", "YYYY-MM-DD"),
            AggregationType::Monthly => ("month", "YYYY-MM"),
        };

        let (sql, p1, p2) = build_aggregation_query(trunc, fmt, start, end);

        let results: Vec<AggregatedData> = match (p1, p2) {
            (Some(a), Some(b)) => sql_query(&sql).bind::<Timestamptz, _>(a).bind::<Timestamptz, _>(b).load(&mut conn),
            (Some(a), None) => sql_query(&sql).bind::<Timestamptz, _>(a).load(&mut conn),
            (None, None) => sql_query(&sql).load(&mut conn),
            _ => unreachable!(),
        }.map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Query error: {}", e)))?;

        diesel::insert_into(query_history::table)
            .values(&NewQueryHistory {
                id: Uuid::new_v4(),
                aggregation_type: agg_type.to_string(),
                start_date: start,
                end_date: end,
            })
            .execute(&mut conn)
            .ok();

        return Ok(Json(results).into_response());
    }

    let mut query = timeseries_data::table.into_boxed();
    if let Some(s) = start {
        query = query.filter(timeseries_data::timestamp.ge(s));
    }
    if let Some(e) = end {
        query = query.filter(timeseries_data::timestamp.le(e));
    }

    let results = query
        .select((timeseries_data::timestamp, timeseries_data::quantity_kwh))
        .order(timeseries_data::timestamp.asc())
        .load::<TimeseriesData>(&mut conn)
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Query error: {}", e)))?;

    Ok(Json(results).into_response())
}
