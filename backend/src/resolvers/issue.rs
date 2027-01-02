use super::{Label, Project, User};

#[allow(non_camel_case_types, non_snake_case)]
pub struct Issue {
    pub id: necrassrs::Id,
    pub key: String,
    pub number: i32,
    pub title: String,
    pub description: String,
    pub status: crate::generated::types::IssueStatus,
    pub priority: i32,
    pub createdAt: String,
    pub updatedAt: String,
}

impl necrassrs::Resolver<crate::generated::fields::Issue::project, crate::AppContext>
    for self::Issue
{
    type Output = Option<self::Project>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Issue::project::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Issue::assignee, crate::AppContext>
    for self::Issue
{
    type Output = Option<self::User>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Issue::assignee::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Issue::creator, crate::AppContext>
    for self::Issue
{
    type Output = self::User;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Issue::creator::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Issue::labels, crate::AppContext>
    for self::Issue
{
    type Output = Vec<self::Label>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Issue::labels::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}
