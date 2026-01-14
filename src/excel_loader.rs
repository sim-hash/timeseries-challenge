use crate::models::NewTimeseriesData;
use crate::schema::timeseries_data;
use anyhow::Context;
use calamine::{Reader, Xlsx, Data};
use chrono::TimeZone;
use diesel::prelude::*;
use diesel::PgConnection;
use uuid::Uuid;

pub fn load_timeseries_from_excel(path: &str) -> anyhow::Result<Vec<NewTimeseriesData>> {
    let mut workbook: Xlsx<_> = calamine::open_workbook(path)
        .with_context(|| format!("Failed to open Excel file at {}", path))?;

    let sheet_name = workbook.sheet_names().first()
        .context("No sheets found")?.clone();

    let range = workbook.worksheet_range(&sheet_name)
        .context("Failed to read sheet")?;

    let mut data = Vec::new();

    for row in range.rows().skip(1) {
        if row.len() < 2 { continue; }

        let timestamp = match &row[0] {
            Data::DateTime(dt) => {
                let naive = dt.as_datetime().context("Bad date")?;
                chrono::Utc.from_utc_datetime(&naive)
            },
            _ => continue,
        };

        let quantity_kwh = match &row[1] {
            Data::Float(f) => *f,
            _ => continue,
        };

        data.push(NewTimeseriesData {
            id: Uuid::new_v4(),
            timestamp,
            quantity_kwh,
        });
    }

    Ok(data)
}

pub fn load_data_if_empty(conn: &mut PgConnection, excel_path: &str) -> anyhow::Result<usize> {
    let count: i64 = timeseries_data::table
        .count()
        .get_result(conn)
        .context("Failed to get existing records")?;

    if count > 0 {
        println!("Data already loaded ({} records), skipping import", count);
        return Ok(count as usize);
    }

    println!("Loading data from Excel file: {}", excel_path);
    let records = load_timeseries_from_excel(excel_path)?;
    let total = records.len();

    for chunk in records.chunks(1000) {
        diesel::insert_into(timeseries_data::table)
            .values(chunk)
            .execute(conn)
            .context("Failed to insert records")?;
    }

    println!("Loaded {} records from Excel file", total);
    Ok(total)
}
