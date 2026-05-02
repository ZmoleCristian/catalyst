pub mod admin;
pub mod dashboard;
pub mod generated;
pub mod not_found;
pub mod welcome;

pub use admin::AdminPage;
pub use dashboard::DashboardPage;
pub use generated::{LoginPage, LogoutPage, ProfilePage, RegisterPage};
pub use not_found::NotFoundPage;
pub use welcome::WelcomePage;
