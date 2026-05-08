use crate::structs::custom::icons::IconKind;
use crate::structs::generated::UserRole;

pub struct NavSection {
    pub key: &'static str,
    pub label: &'static str,
    pub roles: &'static [UserRole],
    pub entries: &'static [NavEntry],
}

pub struct NavEntry {
    pub path: &'static str,
    pub label: &'static str,
    pub icon: Option<IconKind>,
    pub roles: &'static [UserRole],
}
