#![allow(unused_imports, dead_code, clippy::needless_borrow)]

use ::diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, NullableExpressionMethods, PgTextExpressionMethods, QueryDsl};
use crate::structs::generated::postari::{Postari, PostariInsertable, PostariPatch};

pub async fn list(
    conn: &mut ::diesel_async::AsyncPgConnection,
    query: &crate::structs::list_query::ListQuery,
) -> ::std::result::Result<
    crate::structs::list_query::ListResponse<Postari>,
    crate::meltdown::MeltDown,
> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::postari::dsl as schema;

    let total: i64 = ::diesel::QueryDsl::count(schema::postari)
        .get_result::<i64>(conn)
        .await?;

    let offset = ((query.page.saturating_sub(1)) as i64) * (query.page_size as i64);
    let limit = query.page_size as i64;
    let mut q = schema::postari.into_boxed();
    if query.sort.is_empty() {
        q = ::diesel::QueryDsl::order(q, schema::id.asc());
    }
    q = ::diesel::QueryDsl::limit(::diesel::QueryDsl::offset(q, offset), limit);

    let items: ::std::vec::Vec<Postari> = q
        .select(<Postari as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .load::<Postari>(conn)
        .await?;
    Ok(crate::structs::list_query::ListResponse::from_query(
        items, query, total as u64,
    ))
}

pub async fn get(
    conn: &mut ::diesel_async::AsyncPgConnection,
    id: i64,
) -> ::std::result::Result<Postari, crate::meltdown::MeltDown> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::postari::dsl as schema;
    let row: Postari = schema::postari
        .filter(schema::id.eq(id))
        .select(<Postari as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .first::<Postari>(conn)
        .await
        .map_err(|e: ::diesel::result::Error| match e {
            ::diesel::result::Error::NotFound => {
                crate::meltdown::MeltDown::not_found("postari", id.to_string())
            }
            other => crate::meltdown::MeltDown::from(other),
        })?;
    Ok(row)
}

pub async fn create(
    conn: &mut ::diesel_async::AsyncPgConnection,
    input: &PostariInsertable,
) -> ::std::result::Result<Postari, crate::meltdown::MeltDown> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::postari::dsl as schema;
    let row: Postari = ::diesel::insert_into(schema::postari)
        .values(input)
        .returning(<Postari as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .get_result::<Postari>(conn)
        .await?;
    Ok(row)
}

pub async fn update(
    conn: &mut ::diesel_async::AsyncPgConnection,
    id: i64,
    patch: &PostariPatch,
) -> ::std::result::Result<Postari, crate::meltdown::MeltDown> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::postari::dsl as schema;
    let row: Postari = ::diesel::update(schema::postari.filter(schema::id.eq(id)))
        .set(patch)
        .returning(<Postari as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .get_result::<Postari>(conn)
        .await
        .map_err(|e: ::diesel::result::Error| match e {
            ::diesel::result::Error::NotFound => {
                crate::meltdown::MeltDown::not_found("postari", id.to_string())
            }
            other => crate::meltdown::MeltDown::from(other),
        })?;
    Ok(row)
}

pub async fn delete(
    conn: &mut ::diesel_async::AsyncPgConnection,
    id: i64,
) -> ::std::result::Result<(), crate::meltdown::MeltDown> {
    use crate::database::schema::postari::dsl as schema;
    let n: usize = ::diesel_async::RunQueryDsl::execute(
        ::diesel::delete(schema::postari.filter(schema::id.eq(id))),
        conn,
    )
    .await?;
    if n == 0 {
        return Err(crate::meltdown::MeltDown::not_found(
            "postari",
            id.to_string(),
        ));
    }
    Ok(())
}

impl Postari {
    /// Page-fetch with auto-acquired connection. Convenience wrapper around
    /// the txn-friendly module-level list fn.
    pub async fn list(
        query: &crate::structs::list_query::ListQuery,
    ) -> ::std::result::Result<
        crate::structs::list_query::ListResponse<Postari>,
        crate::meltdown::MeltDown,
    > {
        let mut conn = crate::database::acquire_conn().await?;
        self::list(&mut conn, query).await
    }

    /// Auto-conn variant of the module-level get fn.
    pub async fn get(id: i64) -> ::std::result::Result<Postari, crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::get(&mut conn, id).await
    }

    /// Auto-conn variant of the module-level create fn.
    pub async fn create(
        input: &PostariInsertable,
    ) -> ::std::result::Result<Postari, crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::create(&mut conn, input).await
    }

    /// Auto-conn variant of the module-level update fn.
    pub async fn update(
        id: i64,
        patch: &PostariPatch,
    ) -> ::std::result::Result<Postari, crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::update(&mut conn, id, patch).await
    }

    /// Auto-conn variant of the module-level delete fn.
    pub async fn delete(id: i64) -> ::std::result::Result<(), crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::delete(&mut conn, id).await
    }

    /// Lift a wire ListQuery into the typed builder; HTTP integration helper.
    /// Today returns the unfiltered builder; once state-extensions exposes
    /// per-field FilterKind metadata each `(col, value)` pair will dispatch
    /// to the matching scope method.
    pub fn list_from_query(
        _q: &crate::structs::list_query::ListQuery,
    ) -> PostariQuery {
        PostariQuery::new()
    }
}

impl Postari {
    /// Total number of rows in `postari`. Auto-acquires a connection.
    pub async fn count() -> ::std::result::Result<i64, crate::meltdown::MeltDown> {
        use ::diesel_async::RunQueryDsl;
        let mut conn = crate::database::acquire_conn().await?;
        let n: i64 = ::diesel::QueryDsl::count(crate::database::schema::postari::dsl::postari)
            .get_result::<i64>(&mut conn)
            .await
            .map_err(|e: ::diesel::result::Error| match e {
                ::diesel::result::Error::NotFound => {
                    crate::meltdown::MeltDown::not_found("postari", "count".to_string())
                }
                other => crate::meltdown::MeltDown::from(other),
            })?;
        Ok(n)
    }

    /// Convenience: returns the typed builder for chaining filters.
    pub fn query() -> PostariQuery {
        PostariQuery::new()
    }
}

pub struct PostariQuery {
    pub(crate) inner: ::diesel::query_builder::BoxedSelectStatement<
        'static,
        crate::database::schema::postari::SqlType,
        ::diesel::internal::table_macro::FromClause<crate::database::schema::postari::table>,
        ::diesel::pg::Pg,
    >,
}

impl PostariQuery {
    /// Construct a fresh builder.
    pub fn new() -> Self {
        let inner = crate::database::schema::postari::dsl::postari.into_boxed();
        Self {
            inner,
        }
    }

    /// Re-exported constructor shortcut; equivalent to PostariQuery::new.
    pub fn default_query() -> Self {
        Self::new()
    }

    /// Rows whose `created_at` epoch-second value is strictly before `t`.
    pub fn before_created_at(mut self, t: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::created_at.lt(t));
        self
    }

    /// Rows whose `created_at` is strictly after `t`.
    pub fn after_created_at(mut self, t: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::created_at.gt(t));
        self
    }

    /// Rows whose `created_at` falls within `[a, b]` inclusive.
    pub fn between_created_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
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
    /// `WHERE id = ?`
    pub fn where_id_eq(mut self, v: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::id.eq(v));
        self
    }

    /// `WHERE id IN (...)`. Pass an empty slice to match nothing.
    pub fn where_id_in(mut self, vs: &[i64]) -> Self {
        use crate::database::schema::postari::dsl as schema;
        let owned: Vec<i64> = vs.to_vec();
        self.inner = self.inner.filter(schema::id.eq_any(owned));
        self
    }
    /// `WHERE title = ?`
    pub fn where_title_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::title.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_title_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::postari::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::title.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_title_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::postari::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::title.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_title_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::postari::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::title.ilike(pat));
        self
    }
    /// Rows whose `updated_at` epoch-second value is strictly before `t`.
    pub fn before_updated_at(mut self, t: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::updated_at.lt(t));
        self
    }

    /// Rows whose `updated_at` is strictly after `t`.
    pub fn after_updated_at(mut self, t: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::updated_at.gt(t));
        self
    }

    /// Rows whose `updated_at` falls within `[a, b]` inclusive.
    pub fn between_updated_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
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
    /// `WHERE user_id = ?`
    pub fn where_user_id_eq(mut self, v: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::user_id.eq(v));
        self
    }

    /// `WHERE user_id IN (...)`. Pass an empty slice to match nothing.
    pub fn where_user_id_in(mut self, vs: &[i64]) -> Self {
        use crate::database::schema::postari::dsl as schema;
        let owned: Vec<i64> = vs.to_vec();
        self.inner = self.inner.filter(schema::user_id.eq_any(owned));
        self
    }
    /// Filter to rows whose foreign key `user_id` references the given `user` id.
    pub fn by_user(mut self, id: i64) -> Self {
        use crate::database::schema::postari::dsl as schema;
        self.inner = self.inner.filter(schema::user_id.eq(id));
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
    pub fn paginate(self, page: u32, page_size: u32) -> PostariQueryPaginated {
        PostariQueryPaginated {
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
    ) -> ::std::result::Result<::std::option::Option<Postari>, crate::meltdown::MeltDown> {
        use ::diesel_async::RunQueryDsl;
        let mut conn = crate::database::acquire_conn().await?;
        let rows: ::std::vec::Vec<Postari> = ::diesel::QueryDsl::limit(self.inner, 1)
            .select(<Postari as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
            .load::<Postari>(&mut conn)
            .await?;
        Ok(rows.into_iter().next())
    }
}

impl ::std::future::IntoFuture for PostariQuery {
    type Output =
        ::std::result::Result<::std::vec::Vec<Postari>, crate::meltdown::MeltDown>;
    type IntoFuture =
        ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        ::std::boxed::Box::pin(async move {
            use ::diesel_async::RunQueryDsl;
            let mut conn = crate::database::acquire_conn().await?;
            let rows: ::std::vec::Vec<Postari> = self.inner
                .select(<Postari as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
                .load::<Postari>(&mut conn)
                .await?;
            Ok(rows)
        })
    }
}

pub struct PostariQueryPaginated {
    pub(crate) base: PostariQuery,
    pub(crate) page: u32,
    pub(crate) page_size: u32,
}

impl PostariQueryPaginated {
    /// Page index the wrapped query will fetch.
    pub fn page(&self) -> u32 {
        self.page
    }

    /// Page size the wrapped query will fetch.
    pub fn page_size(&self) -> u32 {
        self.page_size
    }
}

impl ::std::future::IntoFuture for PostariQueryPaginated {
    type Output = ::std::result::Result<
        crate::structs::list_query::ListResponse<Postari>,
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
            let items: ::std::vec::Vec<Postari> = q
                .select(<Postari as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
                .load::<Postari>(&mut conn)
                .await?;
            let total = items.len() as u64;
            Ok(crate::structs::list_query::ListResponse::new(
                items,
                self.page,
                self.page_size,
                total,
            ))
        })
    }
}
