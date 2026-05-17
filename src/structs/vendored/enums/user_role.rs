use serde::{Deserialize, Serialize};

#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;

#[cfg(not(target_arch = "wasm32"))]
use diesel::backend::Backend;
#[cfg(not(target_arch = "wasm32"))]
use diesel::deserialize::{self, FromSql, FromSqlRow};
#[cfg(not(target_arch = "wasm32"))]
use diesel::expression::AsExpression;
#[cfg(not(target_arch = "wasm32"))]
use diesel::pg::Pg;
#[cfg(not(target_arch = "wasm32"))]
use diesel::serialize::{self, IsNull, Output, ToSql};

#[cfg(not(target_arch = "wasm32"))]
use crate::database::schema::sql_types::UserRole as UserRoleSqlType;
use crate::meltdown::*;

#[cfg_attr(not(target_arch = "wasm32"), derive(AsExpression, FromSqlRow))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(sql_type = UserRoleSqlType))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UserRole {
    Admin,
    Member,
}

impl UserRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::Admin => "admin",
            UserRole::Member => "member",
        }
    }

    pub fn parse(s: &str) -> Result<Self, MeltDown> {
        match s {
            "admin" => Ok(UserRole::Admin),
            "member" => Ok(UserRole::Member),
            other => Err(MeltDown::new(MeltType::BadRequest, format!("unknown user_role: {}", other))),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl FromSql<UserRoleSqlType, Pg> for UserRole {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"admin" => Ok(UserRole::Admin),
            b"member" => Ok(UserRole::Member),
            other => Err(format!("unknown user_role: {}", String::from_utf8_lossy(other)).into()),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl ToSql<UserRoleSqlType, Pg> for UserRole {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        out.write_all(self.as_str().as_bytes())?;
        Ok(IsNull::No)
    }
}

impl UserRole {
    pub const OPTIONS: &'static [(UserRole, &'static str, Option<&'static str>)] = &[
        (UserRole::Admin, "Admin", None),
        (UserRole::Member, "Member", None),
    ];
}

impl crate::structs::vendored::enum_options::EnumOptions for UserRole {
    fn options() -> &'static [(Self, &'static str, Option<&'static str>)] {
        UserRole::OPTIONS
    }
    fn as_str(&self) -> &'static str {
        UserRole::as_str(self)
    }
    fn parse(s: &str) -> Result<Self, crate::meltdown::MeltDown> {
        UserRole::parse(s)
    }
}

impl ::std::fmt::Display for UserRole {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match Self::OPTIONS.iter().find(|(v, _, _)| *v == *self) {
            Some((_, label, _)) => f.write_str(label),
            None => f.write_str(self.as_str()),
        }
    }
}
