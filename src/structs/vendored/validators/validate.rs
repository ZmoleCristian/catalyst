use crate::meltdown::MeltDown;
use crate::structs::vendored::validators::Rule;

pub trait Validate {
    fn check(&self) -> Result<(), MeltDown>;
    fn rules_for(field: &str) -> &'static [Rule];
}
