pub use catalyst_derive::{EnumIter, EnumLabel, SortFields, SubEnum};

pub trait EnumLabel {
    fn label(&self) -> &'static str;
}

pub trait EnumIter: Sized + Copy + 'static {
    const ALL: &'static [Self];
    const COUNT: usize;
    fn iter() -> ::core::slice::Iter<'static, Self> {
        Self::ALL.iter()
    }
}

pub trait SubEnum<Parent>: ::core::convert::TryFrom<Parent> + ::core::convert::Into<Parent> + Sized {}

pub trait SortFields {
    type Field: Copy
        + 'static
        + Send
        + Sync
        + PartialEq
        + EnumIter
        + EnumLabel
        + ::serde::Serialize
        + ::serde::de::DeserializeOwned;
}
