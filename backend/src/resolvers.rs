pub struct Query;

impl crate::generated::resolvers::QueryResolver<crate::AppContext> for Query {}

impl necrassrs::Resolver<crate::generated::fields::Query::hello, crate::AppContext> for Query {
    type Output = String;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        args: crate::generated::types::Query::hello::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        Ok(format!("Hello, {}", args.name))
    }
}

impl necrassrs::Resolver<crate::generated::fields::Query::authEcho, crate::AppContext> for Query {
    type Output = String;

    async fn resolve(
        &self,
        context: &crate::AppContext,
        _args: crate::generated::types::Query::authEcho::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        Ok(format!(
            "cookie={};auth={}",
            context.cookie.as_deref().unwrap_or("none"),
            context.authorization.as_deref().unwrap_or("none"),
        ))
    }
}
