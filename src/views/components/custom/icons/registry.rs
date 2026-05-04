use crate::structs::custom::icons::IconKind;
use crate::views::components::vendored::icon::Iconic;

impl Iconic for IconKind {
    fn icon_data(self) -> icondata::Icon {
        match self {
            IconKind::Home          => icondata::LuHome,
            IconKind::Search        => icondata::LuSearch,
            IconKind::Settings      => icondata::LuSettings,
            IconKind::User          => icondata::LuUser,
            IconKind::Bell          => icondata::LuBell,
            IconKind::Plus          => icondata::LuPlus,
            IconKind::Pencil        => icondata::LuPencil,
            IconKind::Trash         => icondata::LuTrash2,
            IconKind::Check         => icondata::LuCheck,
            IconKind::X             => icondata::LuX,
            IconKind::ChevronLeft   => icondata::LuChevronLeft,
            IconKind::ChevronRight  => icondata::LuChevronRight,
            IconKind::ChevronDown   => icondata::LuChevronDown,
            IconKind::ArrowRight    => icondata::LuArrowRight,
            IconKind::Sun           => icondata::LuSun,
            IconKind::Moon          => icondata::LuMoon,
            IconKind::Bolt          => icondata::LuZap,
            IconKind::Logout        => icondata::LuLogOut,
            IconKind::Github        => icondata::LuGithub,
            IconKind::Heart         => icondata::LuHeart,
            IconKind::Star          => icondata::LuStar,
            IconKind::Filter        => icondata::LuFilter,
        }
    }

    fn icon_label(self) -> &'static str {
        match self {
            IconKind::Home          => "home",
            IconKind::Search        => "search",
            IconKind::Settings      => "settings",
            IconKind::User          => "user",
            IconKind::Bell          => "bell",
            IconKind::Plus          => "plus",
            IconKind::Pencil        => "pencil",
            IconKind::Trash         => "trash",
            IconKind::Check         => "check",
            IconKind::X             => "close",
            IconKind::ChevronLeft   => "chevron left",
            IconKind::ChevronRight  => "chevron right",
            IconKind::ChevronDown   => "chevron down",
            IconKind::ArrowRight    => "arrow right",
            IconKind::Sun           => "light mode",
            IconKind::Moon          => "dark mode",
            IconKind::Bolt          => "bolt",
            IconKind::Logout        => "log out",
            IconKind::Github        => "github",
            IconKind::Heart         => "heart",
            IconKind::Star          => "star",
            IconKind::Filter        => "filter",
        }
    }
}
