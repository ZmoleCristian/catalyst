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
                roles: &[],
            },
            NavEntry {
                path: "/profile",
                label: "Profile",
                roles: &[],
            },
        ],
    },
];
