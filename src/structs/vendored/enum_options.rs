use crate::meltdown::MeltDown;

pub trait EnumOptions: Sized + Copy + Clone + PartialEq + Eq + 'static {
    fn options() -> &'static [(Self, &'static str, Option<&'static str>)];
    fn as_str(&self) -> &'static str;
    fn parse(s: &str) -> Result<Self, MeltDown>;
}
