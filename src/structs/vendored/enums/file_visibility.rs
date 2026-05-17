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
use crate::database::schema::sql_types::FileVisibility as FileVisibilitySqlType;
use crate::meltdown::*;

#[cfg_attr(not(target_arch = "wasm32"), derive(AsExpression, FromSqlRow))]
#[cfg_attr(not(target_arch = "wasm32"), diesel(sql_type = FileVisibilitySqlType))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileVisibility {
    Private,
    Public,
}

impl FileVisibility {
    pub fn as_str(&self) -> &'static str {
        match self {
            FileVisibility::Private => "private",
            FileVisibility::Public => "public",
        }
    }

    pub fn parse(s: &str) -> Result<Self, MeltDown> {
        match s {
            "private" => Ok(FileVisibility::Private),
            "public" => Ok(FileVisibility::Public),
            other => Err(MeltDown::new(MeltType::BadRequest, format!("unknown file_visibility: {}", other))),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl FromSql<FileVisibilitySqlType, Pg> for FileVisibility {
    fn from_sql(bytes: <Pg as Backend>::RawValue<'_>) -> deserialize::Result<Self> {
        match bytes.as_bytes() {
            b"private" => Ok(FileVisibility::Private),
            b"public" => Ok(FileVisibility::Public),
            other => Err(format!("unknown file_visibility: {}", String::from_utf8_lossy(other)).into()),
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl ToSql<FileVisibilitySqlType, Pg> for FileVisibility {
    fn to_sql<'b>(&'b self, out: &mut Output<'b, '_, Pg>) -> serialize::Result {
        out.write_all(self.as_str().as_bytes())?;
        Ok(IsNull::No)
    }
}

impl FileVisibility {
    pub const OPTIONS: &'static [(FileVisibility, &'static str, Option<&'static str>)] = &[
        (FileVisibility::Private, "Private", None),
        (FileVisibility::Public, "Public", None),
    ];
}

impl crate::structs::vendored::enum_options::EnumOptions for FileVisibility {
    fn options() -> &'static [(Self, &'static str, Option<&'static str>)] {
        FileVisibility::OPTIONS
    }
    fn as_str(&self) -> &'static str {
        FileVisibility::as_str(self)
    }
    fn parse(s: &str) -> Result<Self, crate::meltdown::MeltDown> {
        FileVisibility::parse(s)
    }
}

impl ::std::fmt::Display for FileVisibility {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match Self::OPTIONS.iter().find(|(v, _, _)| *v == *self) {
            Some((_, label, _)) => f.write_str(label),
            None => f.write_str(self.as_str()),
        }
    }
}
