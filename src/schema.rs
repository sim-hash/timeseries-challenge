// @generated automatically by Diesel CLI.

diesel::table! {
    query_history (id) {
        id -> Uuid,
        #[max_length = 20]
        aggregation_type -> Varchar,
        start_date -> Nullable<Timestamptz>,
        end_date -> Nullable<Timestamptz>,
        created_at -> Timestamptz,
    }
}

diesel::table! {
    timeseries_data (id) {
        id -> Uuid,
        timestamp -> Timestamptz,
        quantity_kwh -> Float8,
    }
}

diesel::allow_tables_to_appear_in_same_query!(query_history, timeseries_data,);
