use diesel::prelude::*;
use diesel::sql_types::{Bytea, Timestamp};

#[derive(Queryable, Selectable)]
#[diesel(table_name = crate::schema::users)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct User {
    id: i64,
    username: String,
    password_hash: String,
}

#[derive(Insertable, Queryable, Selectable)]
#[diesel(table_name = crate::schema::sessions)]
#[diesel(check_for_backend(diesel::pg::Pg))]
pub struct Session {
    id: String,
    secret_hash: Bytea,
    created_at: Timestamp
}
