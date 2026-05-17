pub use crate::structs::custom::meltdown::AppProvider;

use crate::services::vendored::meltdown::{MeltDown, MeltMessageProvider};

impl MeltMessageProvider for AppProvider {
    fn user_message(&self, _m: &MeltDown) -> Option<String> {
        None
    }
}
