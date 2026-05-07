use diesel::{ExpressionMethods, OptionalExtension, QueryDsl, SelectableHelper};
use diesel_async::{AsyncPgConnection, RunQueryDsl};

use crate::{
    database::schema::users::dsl as users_dsl,
    meltdown::*,
    structs::{generated::UserRole, User},
};

pub async fn find_by_email(conn: &mut AsyncPgConnection, email: &str) -> Result<Option<User>, MeltDown> {
    users_dsl::users
        .filter(users_dsl::email.eq(email))
        .filter(users_dsl::deleted_at.is_null())
        .select(User::as_select())
        .first::<User>(conn)
        .await
        .optional()
        .map_err(|e| MeltDown::from(e).with_context("operation", "find_user_by_email"))
}

pub async fn set_role(conn: &mut AsyncPgConnection, id: i64, role: UserRole) -> Result<User, MeltDown> {
    diesel::update(users_dsl::users.filter(users_dsl::id.eq(id)))
        .set(users_dsl::role.eq(role))
        .returning(User::as_select())
        .get_result::<User>(conn)
        .await
        .map_err(|e| MeltDown::from(e).with_context("operation", "set_user_role"))
}
