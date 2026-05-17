#![allow(unused_imports, dead_code, clippy::needless_borrow)]

use ::diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, NullableExpressionMethods, PgTextExpressionMethods, QueryDsl};
use crate::structs::vendored::file_rows::{File, FileInsertable};

pub async fn get(
    conn: &mut ::diesel_async::AsyncPgConnection,
    id: i64,
) -> ::std::result::Result<File, crate::meltdown::MeltDown> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::files::dsl as schema;
    let row: File = schema::files
        .filter(schema::id.eq(id))
        .select(<File as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .first::<File>(conn)
        .await
        .map_err(|e: ::diesel::result::Error| match e {
            ::diesel::result::Error::NotFound => {
                crate::meltdown::MeltDown::not_found("files", id.to_string())
            }
            other => crate::meltdown::MeltDown::from(other),
        })?;
    Ok(row)
}

pub async fn create(
    conn: &mut ::diesel_async::AsyncPgConnection,
    input: &FileInsertable,
) -> ::std::result::Result<File, crate::meltdown::MeltDown> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::files::dsl as schema;
    let row: File = ::diesel::insert_into(schema::files)
        .values(input)
        .returning(<File as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .get_result::<File>(conn)
        .await?;
    Ok(row)
}


impl File {
    /// Auto-conn variant of the module-level get fn.
    pub async fn get(id: i64) -> ::std::result::Result<File, crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::get(&mut conn, id).await
    }

    /// Auto-conn variant of the module-level create fn.
    pub async fn create(
        input: &FileInsertable,
    ) -> ::std::result::Result<File, crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::create(&mut conn, input).await
    }

}

impl File {
    /// Total number of rows in `files`. Auto-acquires a connection.
    pub async fn count() -> ::std::result::Result<i64, crate::meltdown::MeltDown> {
        use ::diesel_async::RunQueryDsl;
        let mut conn = crate::database::acquire_conn().await?;
        let n: i64 = ::diesel::QueryDsl::count(crate::database::schema::files::dsl::files)
            .get_result::<i64>(&mut conn)
            .await
            .map_err(|e: ::diesel::result::Error| match e {
                ::diesel::result::Error::NotFound => {
                    crate::meltdown::MeltDown::not_found("files", "count".to_string())
                }
                other => crate::meltdown::MeltDown::from(other),
            })?;
        Ok(n)
    }

    /// Convenience: returns the typed builder for chaining filters.
    pub fn query() -> FileQuery {
        FileQuery::new()
    }
}

pub struct FileQuery {
    pub(crate) inner: ::diesel::query_builder::BoxedSelectStatement<
        'static,
        crate::database::schema::files::SqlType,
        ::diesel::internal::table_macro::FromClause<crate::database::schema::files::table>,
        ::diesel::pg::Pg,
    >,
}

impl FileQuery {
    /// Construct a fresh builder.
    pub fn new() -> Self {
        let inner = crate::database::schema::files::dsl::files.into_boxed();
        Self {
            inner,
        }
    }

    /// Re-exported constructor shortcut; equivalent to FileQuery::new.
    pub fn default_query() -> Self {
        Self::new()
    }

    /// Rows whose `created_at` epoch-second value is strictly before `t`.
    pub fn before_created_at(mut self, t: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::created_at.lt(t));
        self
    }

    /// Rows whose `created_at` is strictly after `t`.
    pub fn after_created_at(mut self, t: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::created_at.gt(t));
        self
    }

    /// Rows whose `created_at` falls within `[a, b]` inclusive.
    pub fn between_created_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::created_at.between(a, b));
        self
    }

    /// Rows whose `created_at` falls within today (UTC, epoch seconds).
    pub fn created_at_today(self) -> Self {
        let now = ::chrono::Utc::now();
        let day_start = match now.date_naive().and_hms_opt(0, 0, 0) {
            Some(naive) => naive.and_utc().timestamp(),
            None => now.timestamp(),
        };
        let end = day_start + 86_400;
        self.between_created_at(day_start, end)
    }

    /// Rows whose `created_at` falls within the last 7 days (UTC, epoch seconds).
    pub fn created_at_this_week(self) -> Self {
        let end = ::chrono::Utc::now().timestamp();
        let start = end - 7 * 86_400;
        self.between_created_at(start, end)
    }

    /// Rows whose `created_at` falls within the last `n` days (UTC, epoch seconds).
    pub fn created_at_last_n_days(self, n: i64) -> Self {
        let end = ::chrono::Utc::now().timestamp();
        let start = end - n * 86_400;
        self.between_created_at(start, end)
    }
    /// Rows whose `deleted_at` epoch-second value is strictly before `t`.
    pub fn before_deleted_at(mut self, t: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.lt(t));
        self
    }

    /// Rows whose `deleted_at` is strictly after `t`.
    pub fn after_deleted_at(mut self, t: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.gt(t));
        self
    }

    /// Rows whose `deleted_at` falls within `[a, b]` inclusive.
    pub fn between_deleted_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.between(a, b));
        self
    }

    /// Rows whose `deleted_at` falls within today (UTC, epoch seconds).
    pub fn deleted_at_today(self) -> Self {
        let now = ::chrono::Utc::now();
        let day_start = match now.date_naive().and_hms_opt(0, 0, 0) {
            Some(naive) => naive.and_utc().timestamp(),
            None => now.timestamp(),
        };
        let end = day_start + 86_400;
        self.between_deleted_at(day_start, end)
    }

    /// Rows whose `deleted_at` falls within the last 7 days (UTC, epoch seconds).
    pub fn deleted_at_this_week(self) -> Self {
        let end = ::chrono::Utc::now().timestamp();
        let start = end - 7 * 86_400;
        self.between_deleted_at(start, end)
    }

    /// Rows whose `deleted_at` falls within the last `n` days (UTC, epoch seconds).
    pub fn deleted_at_last_n_days(self, n: i64) -> Self {
        let end = ::chrono::Utc::now().timestamp();
        let start = end - n * 86_400;
        self.between_deleted_at(start, end)
    }
    /// Filter to rows where `deleted_at` IS NULL.
    pub fn deleted_at_null(mut self) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.is_null());
        self
    }

    /// Filter to rows where `deleted_at` IS NOT NULL.
    pub fn deleted_at_not_null(mut self) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.is_not_null());
        self
    }
    /// `WHERE id = ?`
    pub fn where_id_eq(mut self, v: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::id.eq(v));
        self
    }

    /// `WHERE id IN (...)`. Pass an empty slice to match nothing.
    pub fn where_id_in(mut self, vs: &[i64]) -> Self {
        use crate::database::schema::files::dsl as schema;
        let owned: Vec<i64> = vs.to_vec();
        self.inner = self.inner.filter(schema::id.eq_any(owned));
        self
    }
    /// `WHERE mime = ?`
    pub fn where_mime_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::mime.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_mime_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::mime.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_mime_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::mime.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_mime_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::mime.ilike(pat));
        self
    }
    /// `WHERE owner_id = ?`
    pub fn where_owner_id_eq(mut self, v: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::owner_id.eq(v));
        self
    }

    /// `WHERE owner_id IN (...)`. Pass an empty slice to match nothing.
    pub fn where_owner_id_in(mut self, vs: &[i64]) -> Self {
        use crate::database::schema::files::dsl as schema;
        let owned: Vec<i64> = vs.to_vec();
        self.inner = self.inner.filter(schema::owner_id.eq_any(owned));
        self
    }
    /// Filter to rows whose foreign key `owner_id` references the given `owner` id.
    pub fn by_owner(mut self, id: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::owner_id.eq(id));
        self
    }
    /// `WHERE path = ?`
    pub fn where_path_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::path.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_path_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::path.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_path_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::path.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_path_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::path.ilike(pat));
        self
    }
    /// `WHERE size = ?`
    pub fn where_size_eq(mut self, v: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::size.eq(v));
        self
    }

    /// `WHERE size > ?`
    pub fn where_size_gt(mut self, v: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::size.gt(v));
        self
    }

    /// `WHERE size < ?`
    pub fn where_size_lt(mut self, v: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::size.lt(v));
        self
    }

    /// `WHERE size BETWEEN a AND b` inclusive.
    pub fn where_size_between(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::size.between(a, b));
        self
    }

    /// `WHERE size IN (...)`. Pass an empty slice to match nothing.
    pub fn where_size_in(mut self, vs: &[i64]) -> Self {
        use crate::database::schema::files::dsl as schema;
        let owned: Vec<i64> = vs.to_vec();
        self.inner = self.inner.filter(schema::size.eq_any(owned));
        self
    }
    /// Rows whose `updated_at` epoch-second value is strictly before `t`.
    pub fn before_updated_at(mut self, t: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::updated_at.lt(t));
        self
    }

    /// Rows whose `updated_at` is strictly after `t`.
    pub fn after_updated_at(mut self, t: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::updated_at.gt(t));
        self
    }

    /// Rows whose `updated_at` falls within `[a, b]` inclusive.
    pub fn between_updated_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::updated_at.between(a, b));
        self
    }

    /// Rows whose `updated_at` falls within today (UTC, epoch seconds).
    pub fn updated_at_today(self) -> Self {
        let now = ::chrono::Utc::now();
        let day_start = match now.date_naive().and_hms_opt(0, 0, 0) {
            Some(naive) => naive.and_utc().timestamp(),
            None => now.timestamp(),
        };
        let end = day_start + 86_400;
        self.between_updated_at(day_start, end)
    }

    /// Rows whose `updated_at` falls within the last 7 days (UTC, epoch seconds).
    pub fn updated_at_this_week(self) -> Self {
        let end = ::chrono::Utc::now().timestamp();
        let start = end - 7 * 86_400;
        self.between_updated_at(start, end)
    }

    /// Rows whose `updated_at` falls within the last `n` days (UTC, epoch seconds).
    pub fn updated_at_last_n_days(self, n: i64) -> Self {
        let end = ::chrono::Utc::now().timestamp();
        let start = end - n * 86_400;
        self.between_updated_at(start, end)
    }
    /// `WHERE variants = ?`
    pub fn where_variants_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::variants.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_variants_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::variants.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_variants_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::variants.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_variants_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::files::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::variants.ilike(pat));
        self
    }
    /// Filter to rows whose `visibility` matches the given enum variant.
    pub fn where_visibility(mut self, v: crate::structs::vendored::enums::FileVisibility) -> Self {
        use crate::database::schema::files::dsl as schema;
        self.inner = self.inner.filter(schema::visibility.eq(v));
        self
    }

    /// Apply a typed sort. The Sort enum will be threaded once the
    /// generated structs module exposes it; today this is a no-op so
    /// signatures stay stable.
    pub fn order_by(self, _sort: ()) -> Self {
        self
    }

    /// Bind an explicit connection (transaction-bound variant).
    pub fn with_conn<'a>(self, _conn: &'a mut ::diesel_async::AsyncPgConnection) -> Self {
        self
    }

    /// Wrap the in-flight query for paginated execution.
    pub fn paginate(self, page: u32, page_size: u32) -> FileQueryPaginated {
        FileQueryPaginated {
            base: self,
            page,
            page_size,
        }
    }

    /// Count rows matching the in-flight filters.
    pub async fn count(self) -> ::std::result::Result<i64, crate::meltdown::MeltDown> {
        use ::diesel_async::RunQueryDsl;
        let mut conn = crate::database::acquire_conn().await?;
        let n: i64 = ::diesel::QueryDsl::count(self.inner)
            .get_result::<i64>(&mut conn)
            .await?;
        Ok(n)
    }

    /// `true` when at least one row matches the in-flight filters.
    pub async fn exists(self) -> ::std::result::Result<bool, crate::meltdown::MeltDown> {
        let n = self.count().await?;
        Ok(n > 0)
    }

    /// Return the first matching row, if any.
    pub async fn first(
        self,
    ) -> ::std::result::Result<::std::option::Option<File>, crate::meltdown::MeltDown> {
        use ::diesel_async::RunQueryDsl;
        let mut conn = crate::database::acquire_conn().await?;
        let rows: ::std::vec::Vec<File> = ::diesel::QueryDsl::limit(self.inner, 1)
            .select(<File as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
            .load::<File>(&mut conn)
            .await?;
        Ok(rows.into_iter().next())
    }
}

impl ::std::future::IntoFuture for FileQuery {
    type Output =
        ::std::result::Result<::std::vec::Vec<File>, crate::meltdown::MeltDown>;
    type IntoFuture =
        ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        ::std::boxed::Box::pin(async move {
            use ::diesel_async::RunQueryDsl;
            let mut conn = crate::database::acquire_conn().await?;
            let rows: ::std::vec::Vec<File> = self.inner
                .select(<File as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
                .load::<File>(&mut conn)
                .await?;
            Ok(rows)
        })
    }
}

pub struct FileQueryPaginated {
    pub(crate) base: FileQuery,
    pub(crate) page: u32,
    pub(crate) page_size: u32,
}

impl FileQueryPaginated {
    /// Page index the wrapped query will fetch.
    pub fn page(&self) -> u32 {
        self.page
    }

    /// Page size the wrapped query will fetch.
    pub fn page_size(&self) -> u32 {
        self.page_size
    }
}

impl ::std::future::IntoFuture for FileQueryPaginated {
    type Output = ::std::result::Result<
        crate::structs::vendored::list_query::Page<File>,
        crate::meltdown::MeltDown,
    >;
    type IntoFuture =
        ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        ::std::boxed::Box::pin(async move {
            use ::diesel_async::RunQueryDsl;
            let mut conn = crate::database::acquire_conn().await?;
            let count_q = self.base.inner;
            let offset = ((self.page.saturating_sub(1)) as i64) * (self.page_size as i64);
            let limit = self.page_size as i64;
            let q = ::diesel::QueryDsl::limit(::diesel::QueryDsl::offset(count_q, offset), limit);
            let items: ::std::vec::Vec<File> = q
                .select(<File as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
                .load::<File>(&mut conn)
                .await?;
            let total = items.len() as i64;
            Ok(crate::structs::vendored::list_query::Page::offset(
                items,
                total,
                self.page,
                self.page_size,
            ))
        })
    }
}
