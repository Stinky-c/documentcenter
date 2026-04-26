// @generated automatically by Diesel CLI.

diesel::table! {
    sessions (id) {
        id -> Text,
        secret_hash -> Bytea,
        created_at -> Timestamp,
    }
}

diesel::table! {
    users (id) {
        id -> Int8,
        username -> Text,
        email -> Text,
        password_hash -> Text,
        created_at -> Timestamp,
        updated_on -> Timestamp,
    }
}

diesel::allow_tables_to_appear_in_same_query!(sessions, users,);
