use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::{AsyncPgConnection, RunQueryDsl};

use crate::{
    database::schema::files::dsl as files_dsl,
    meltdown::*,
    structs::{
        file_visibility::FileVisibility,
        files::{File, FileInsertable},
    },
};

pub async fn create(conn: &mut AsyncPgConnection, input: &FileInsertable) -> Result<File, MeltDown> {
    diesel::insert_into(files_dsl::files)
        .values(input)
        .returning(File::as_select())
        .get_result::<File>(conn)
        .await
        .map_err(|e| MeltDown::from(e).with_context("operation", "create_file"))
}

pub async fn find_by_id_active(conn: &mut AsyncPgConnection, id: i64) -> Result<Option<File>, MeltDown> {
    files_dsl::files
        .filter(files_dsl::id.eq(id))
        .filter(files_dsl::deleted_at.is_null())
        .select(File::as_select())
        .first::<File>(conn)
        .await
        .optional()
        .map_err(|e| MeltDown::from(e).with_context("operation", "find_file_by_id"))
}

pub async fn set_visibility(conn: &mut AsyncPgConnection, id: i64, visibility: FileVisibility) -> Result<File, MeltDown> {
    let now = chrono::Utc::now().timestamp();
    diesel::update(files_dsl::files.filter(files_dsl::id.eq(id)))
        .set((files_dsl::visibility.eq(visibility), files_dsl::updated_at.eq(now)))
        .returning(File::as_select())
        .get_result::<File>(conn)
        .await
        .map_err(|e| MeltDown::from(e).with_context("operation", "set_file_visibility"))
}

pub async fn finalize_processing(conn: &mut AsyncPgConnection, id: i64, canonical_size: i64, variants_json: String) -> Result<File, MeltDown> {
    let now = chrono::Utc::now().timestamp();
    diesel::update(files_dsl::files.filter(files_dsl::id.eq(id)))
        .set((files_dsl::size.eq(canonical_size), files_dsl::variants.eq(variants_json), files_dsl::updated_at.eq(now)))
        .returning(File::as_select())
        .get_result::<File>(conn)
        .await
        .map_err(|e| MeltDown::from(e).with_context("operation", "finalize_file_processing"))
}

pub async fn soft_delete(conn: &mut AsyncPgConnection, id: i64) -> Result<File, MeltDown> {
    let now = chrono::Utc::now().timestamp();
    diesel::update(files_dsl::files.filter(files_dsl::id.eq(id)))
        .set((files_dsl::deleted_at.eq(Some(now)), files_dsl::updated_at.eq(now)))
        .returning(File::as_select())
        .get_result::<File>(conn)
        .await
        .map_err(|e| MeltDown::from(e).with_context("operation", "soft_delete_file"))
}
