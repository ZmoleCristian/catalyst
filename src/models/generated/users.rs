#![allow(unused_imports, dead_code, clippy::needless_borrow)]

use ::diesel::{BoolExpressionMethods, ExpressionMethods, JoinOnDsl, NullableExpressionMethods, PgTextExpressionMethods, QueryDsl};
use crate::structs::generated::users::{User, UserInsertable};

pub async fn get(
    conn: &mut ::diesel_async::AsyncPgConnection,
    id: i64,
) -> ::std::result::Result<User, crate::meltdown::MeltDown> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::users::dsl as schema;
    let row: User = schema::users
        .filter(schema::id.eq(id))
        .select(<User as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .first::<User>(conn)
        .await
        .map_err(|e: ::diesel::result::Error| match e {
            ::diesel::result::Error::NotFound => {
                crate::meltdown::MeltDown::not_found("users", id.to_string())
            }
            other => crate::meltdown::MeltDown::from(other),
        })?;
    Ok(row)
}

pub async fn create(
    conn: &mut ::diesel_async::AsyncPgConnection,
    input: &UserInsertable,
) -> ::std::result::Result<User, crate::meltdown::MeltDown> {
    use ::diesel_async::RunQueryDsl;
    use crate::database::schema::users::dsl as schema;
    let row: User = ::diesel::insert_into(schema::users)
        .values(input)
        .returning(<User as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
        .get_result::<User>(conn)
        .await?;
    Ok(row)
}


impl User {
    /// Auto-conn variant of the module-level get fn.
    pub async fn get(id: i64) -> ::std::result::Result<User, crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::get(&mut conn, id).await
    }

    /// Auto-conn variant of the module-level create fn.
    pub async fn create(
        input: &UserInsertable,
    ) -> ::std::result::Result<User, crate::meltdown::MeltDown> {
        let mut conn = crate::database::acquire_conn().await?;
        self::create(&mut conn, input).await
    }

}

impl User {
    /// Total number of rows in `users`. Auto-acquires a connection.
    pub async fn count() -> ::std::result::Result<i64, crate::meltdown::MeltDown> {
        use ::diesel_async::RunQueryDsl;
        let mut conn = crate::database::acquire_conn().await?;
        let n: i64 = ::diesel::QueryDsl::count(crate::database::schema::users::dsl::users)
            .get_result::<i64>(&mut conn)
            .await
            .map_err(|e: ::diesel::result::Error| match e {
                ::diesel::result::Error::NotFound => {
                    crate::meltdown::MeltDown::not_found("users", "count".to_string())
                }
                other => crate::meltdown::MeltDown::from(other),
            })?;
        Ok(n)
    }

    /// Convenience: returns the typed builder for chaining filters.
    pub fn query() -> UserQuery {
        UserQuery::new()
    }
}

pub struct UserQuery {
    pub(crate) inner: ::diesel::query_builder::BoxedSelectStatement<
        'static,
        crate::database::schema::users::SqlType,
        ::diesel::internal::table_macro::FromClause<crate::database::schema::users::table>,
        ::diesel::pg::Pg,
    >,
}

impl UserQuery {
    /// Construct a fresh builder.
    pub fn new() -> Self {
        let inner = crate::database::schema::users::dsl::users.into_boxed();
        Self {
            inner,
        }
    }

    /// Re-exported constructor shortcut; equivalent to UserQuery::new.
    pub fn default_query() -> Self {
        Self::new()
    }

    /// Rows whose `created_at` epoch-second value is strictly before `t`.
    pub fn before_created_at(mut self, t: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::created_at.lt(t));
        self
    }

    /// Rows whose `created_at` is strictly after `t`.
    pub fn after_created_at(mut self, t: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::created_at.gt(t));
        self
    }

    /// Rows whose `created_at` falls within `[a, b]` inclusive.
    pub fn between_created_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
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
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.lt(t));
        self
    }

    /// Rows whose `deleted_at` is strictly after `t`.
    pub fn after_deleted_at(mut self, t: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.gt(t));
        self
    }

    /// Rows whose `deleted_at` falls within `[a, b]` inclusive.
    pub fn between_deleted_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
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
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.is_null());
        self
    }

    /// Filter to rows where `deleted_at` IS NOT NULL.
    pub fn deleted_at_not_null(mut self) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::deleted_at.is_not_null());
        self
    }
    /// `WHERE email = ?`
    pub fn where_email_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::email.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_email_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::email.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_email_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::email.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_email_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::email.ilike(pat));
        self
    }
    /// `WHERE first_name = ?`
    pub fn where_first_name_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::first_name.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_first_name_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::first_name.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_first_name_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::first_name.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_first_name_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::first_name.ilike(pat));
        self
    }
    /// `WHERE id = ?`
    pub fn where_id_eq(mut self, v: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::id.eq(v));
        self
    }

    /// `WHERE id IN (...)`. Pass an empty slice to match nothing.
    pub fn where_id_in(mut self, vs: &[i64]) -> Self {
        use crate::database::schema::users::dsl as schema;
        let owned: Vec<i64> = vs.to_vec();
        self.inner = self.inner.filter(schema::id.eq_any(owned));
        self
    }
    /// `WHERE last_name = ?`
    pub fn where_last_name_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::last_name.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_last_name_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::last_name.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_last_name_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::last_name.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_last_name_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::last_name.ilike(pat));
        self
    }
    /// `WHERE password_hash = ?`
    pub fn where_password_hash_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::password_hash.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_password_hash_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::password_hash.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_password_hash_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::password_hash.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_password_hash_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::password_hash.ilike(pat));
        self
    }
    /// `WHERE phone = ?`
    pub fn where_phone_eq(mut self, s: impl Into<String>) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::phone.eq(s.into()));
        self
    }

    /// Case-insensitive `ILIKE %?%`.
    pub fn where_phone_contains(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}%", s.as_ref());
        self.inner = self.inner.filter(schema::phone.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE ?%`.
    pub fn where_phone_starts_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("{}%", s.as_ref());
        self.inner = self.inner.filter(schema::phone.ilike(pat));
        self
    }

    /// Case-insensitive `ILIKE %?`.
    pub fn where_phone_ends_with(mut self, s: impl AsRef<str>) -> Self {
        use crate::database::schema::users::dsl as schema;
        let pat = format!("%{}", s.as_ref());
        self.inner = self.inner.filter(schema::phone.ilike(pat));
        self
    }
    /// Filter to rows whose `role` matches the given enum variant.
    pub fn where_role(mut self, v: crate::structs::generated::enums::UserRole) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::role.eq(v));
        self
    }
    /// Rows whose `updated_at` epoch-second value is strictly before `t`.
    pub fn before_updated_at(mut self, t: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::updated_at.lt(t));
        self
    }

    /// Rows whose `updated_at` is strictly after `t`.
    pub fn after_updated_at(mut self, t: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
        self.inner = self.inner.filter(schema::updated_at.gt(t));
        self
    }

    /// Rows whose `updated_at` falls within `[a, b]` inclusive.
    pub fn between_updated_at(mut self, a: i64, b: i64) -> Self {
        use crate::database::schema::users::dsl as schema;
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
    pub fn paginate(self, page: u32, page_size: u32) -> UserQueryPaginated {
        UserQueryPaginated {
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
    ) -> ::std::result::Result<::std::option::Option<User>, crate::meltdown::MeltDown> {
        use ::diesel_async::RunQueryDsl;
        let mut conn = crate::database::acquire_conn().await?;
        let rows: ::std::vec::Vec<User> = ::diesel::QueryDsl::limit(self.inner, 1)
            .select(<User as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
            .load::<User>(&mut conn)
            .await?;
        Ok(rows.into_iter().next())
    }
}

impl ::std::future::IntoFuture for UserQuery {
    type Output =
        ::std::result::Result<::std::vec::Vec<User>, crate::meltdown::MeltDown>;
    type IntoFuture =
        ::std::pin::Pin<::std::boxed::Box<dyn ::std::future::Future<Output = Self::Output> + Send>>;

    fn into_future(self) -> Self::IntoFuture {
        ::std::boxed::Box::pin(async move {
            use ::diesel_async::RunQueryDsl;
            let mut conn = crate::database::acquire_conn().await?;
            let rows: ::std::vec::Vec<User> = self.inner
                .select(<User as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
                .load::<User>(&mut conn)
                .await?;
            Ok(rows)
        })
    }
}

pub struct UserQueryPaginated {
    pub(crate) base: UserQuery,
    pub(crate) page: u32,
    pub(crate) page_size: u32,
}

impl UserQueryPaginated {
    /// Page index the wrapped query will fetch.
    pub fn page(&self) -> u32 {
        self.page
    }

    /// Page size the wrapped query will fetch.
    pub fn page_size(&self) -> u32 {
        self.page_size
    }
}

impl ::std::future::IntoFuture for UserQueryPaginated {
    type Output = ::std::result::Result<
        crate::structs::list_query::ListResponse<User>,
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
            let items: ::std::vec::Vec<User> = q
                .select(<User as ::diesel::SelectableHelper<::diesel::pg::Pg>>::as_select())
                .load::<User>(&mut conn)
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
