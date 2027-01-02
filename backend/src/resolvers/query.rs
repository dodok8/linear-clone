use super::{User, Workspace};

impl necrassrs::Resolver<crate::generated::fields::Query::node, crate::AppContext> for super::Query {
    type Output = Option<crate::generated::types::Node>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Query::node::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Query::nodes, crate::AppContext> for super::Query {
    type Output = Vec<Option<crate::generated::types::Node>>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Query::nodes::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Query::viewer, crate::AppContext> for super::Query {
    type Output = Option<self::User>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Query::viewer::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Query::workspace, crate::AppContext>
    for super::Query
{
    type Output = Option<self::Workspace>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Query::workspace::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}

impl necrassrs::Resolver<crate::generated::fields::Query::workspaces, crate::AppContext>
    for super::Query
{
    type Output = Vec<self::Workspace>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Query::workspaces::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}
