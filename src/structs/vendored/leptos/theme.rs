use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
}

impl Theme {
    pub fn as_str(&self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Theme::Light => Theme::Dark,
            Theme::Dark => Theme::Light,
        }
    }

    pub fn from_cookie(s: &str) -> Option<Self> {
        let trimmed = s.trim();
        if trimmed == "light" {
            Some(Theme::Light)
        } else if trimmed == "dark" {
            Some(Theme::Dark)
        } else {
            None
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Dark
    }
}
