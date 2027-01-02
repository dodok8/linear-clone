mod issue;
mod label;
mod project;
mod query;
mod user;
mod workspace;

pub use self::issue::Issue;
pub use self::label::Label;
pub use self::project::Project;
pub use self::user::User;
pub use self::workspace::Workspace;

pub struct Query;

impl crate::generated::resolvers::QueryResolver<crate::AppContext> for Query {}
