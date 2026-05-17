use crate::structs::custom::icons::IconKind;
use crate::structs::generated::UserRole;
use crate::structs::vendored::leptos::{NavEntry, NavSection};

pub static NAV_INVENTORY: &[NavSection] = &[
    NavSection {
        key: "main",
        label: "Main",
        roles: &[],
        entries: &[
            NavEntry {
                path: "/dashboard",
                label: "Dashboard",
                icon: Some(IconKind::Home),
                roles: &[],
            },
            NavEntry {
                path: "/profile",
                label: "Profile",
                icon: Some(IconKind::User),
                roles: &[],
            },
        ],
    },
    NavSection {
        key: "admin",
        label: "Admin",
        roles: &[UserRole::Admin],
        entries: &[
            NavEntry {
                path: "/admin",
                label: "Overview",
                icon: Some(IconKind::Activity),
                roles: &[UserRole::Admin],
            },
        ],
    },
];
