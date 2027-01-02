use super::{Issue, Label, Project};

#[allow(non_camel_case_types, non_snake_case)]
pub struct Workspace {
    pub id: necrassrs::Id,
    pub slug: String,
    pub name: String,
    pub issuePrefix: String,
}

impl necrassrs::Resolver<crate::generated::fields::Workspace::issue, crate::AppContext>
    for self::Workspace
{
    type Output = Option<self::Issue>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Workspace::issue::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Workspace::issues, crate::AppContext>
    for self::Workspace
{
    type Output = necrassrs::relay::Connection<self::Issue>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Workspace::issues::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Workspace::labels, crate::AppContext>
    for self::Workspace
{
    type Output = Vec<self::Label>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Workspace::labels::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Workspace::projects, crate::AppContext>
    for self::Workspace
{
    type Output = Vec<self::Project>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Workspace::projects::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}
