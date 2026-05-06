use serde::{Deserialize, Serialize};

use crate::meltdown::{MeltDown, MeltType};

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

    pub fn from_cookie(s: &str) -> Result<Self, MeltDown> {
        let trimmed = s.trim();
        if trimmed == "light" {
            Ok(Theme::Light)
        } else if trimmed == "dark" {
            Ok(Theme::Dark)
        } else {
            Err(MeltDown::new(MeltType::ValidationFailed, format!("unknown theme cookie value: {:?}", trimmed)))
        }
    }
}

impl Default for Theme {
    fn default() -> Self {
        Theme::Dark
    }
}
