use crate::services::vendored::meltdown::{MeltDown, MeltMessageProvider};
pub use crate::structs::meltdown::AppProvider;

impl MeltMessageProvider for AppProvider {
    fn user_message(&self, _m: &MeltDown) -> Option<String> {
        None
    }
}
