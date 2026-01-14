use chrono::{DateTime, Utc};
use diesel::prelude::*;
use diesel::sql_types::{Text, Double};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::schema::{query_history, timeseries_data};

#[derive(Debug, Deserialize)]
pub enum AggregationType {
    Hourly,
    DayOfMonth,
    Monthly,
}

impl std::fmt::Display for AggregationType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AggregationType::Hourly => write!(f, "hourly"),
            AggregationType::DayOfMonth => write!(f, "day_of_month"),
            AggregationType::Monthly => write!(f, "monthly"),
        }
    }
}

#[derive(Queryable, Serialize, Debug)]
pub struct TimeseriesData {
    pub timestamp: DateTime<Utc>,
    pub quantity_kwh: f64,
}

#[derive(Insertable)]
#[diesel(table_name = timeseries_data)]
pub struct NewTimeseriesData {
    pub id: Uuid,
    pub timestamp: DateTime<Utc>,
    pub quantity_kwh: f64,
}

#[derive(Queryable, Serialize, Debug)]
pub struct QueryHistory {
    pub aggregation_type: String,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

#[derive(Insertable)]
#[diesel(table_name = query_history)]
pub struct NewQueryHistory {
    pub id: Uuid,
    pub aggregation_type: String,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct QueryParams {
    pub aggregation: Option<AggregationType>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Serialize, QueryableByName)]
pub struct AggregatedData {
    #[diesel(sql_type = Text)]
    pub period: String,
    #[diesel(sql_type = Double)]
    pub total_kwh: f64,
}
