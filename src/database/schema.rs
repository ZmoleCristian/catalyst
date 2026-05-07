// @generated automatically by Diesel CLI.

pub mod sql_types {
    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "file_visibility"))]
    pub struct FileVisibility;

    #[derive(diesel::sql_types::SqlType)]
    #[diesel(postgres_type(name = "user_role"))]
    pub struct UserRole;
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::FileVisibility;

    files (id) {
        id -> Int8,
        owner_id -> Int8,
        path -> Text,
        mime -> Text,
        size -> Int8,
        visibility -> FileVisibility,
        variants -> Text,
        created_at -> Int8,
        updated_at -> Int8,
        deleted_at -> Nullable<Int8>,
    }
}

diesel::table! {
    fuses (id) {
        id -> Int8,
        name -> Text,
        flow_name -> Text,
        schedule_kind -> Text,
        schedule_spec -> Text,
        enabled -> Bool,
        last_run_at -> Nullable<Timestamptz>,
        last_run_status -> Nullable<Text>,
        last_error -> Nullable<Text>,
        next_run_at -> Timestamptz,
        run_count -> Int8,
        created_at -> Timestamptz,
        updated_at -> Timestamptz,
    }
}

diesel::table! {
    sessions (id) {
        id -> Int8,
        user_id -> Int8,
        token -> Text,
        expires_at -> Int8,
        created_at -> Int8,
    }
}

diesel::table! {
    use diesel::sql_types::*;
    use super::sql_types::UserRole;

    users (id) {
        id -> Int8,
        email -> Text,
        password_hash -> Text,
        role -> UserRole,
        first_name -> Text,
        last_name -> Text,
        #[max_length = 20]
        phone -> Varchar,
        created_at -> Int8,
        updated_at -> Int8,
        deleted_at -> Nullable<Int8>,
    }
}

diesel::joinable!(files -> users (owner_id));
diesel::joinable!(sessions -> users (user_id));

diesel::allow_tables_to_appear_in_same_query!(files, fuses, sessions, users,);
