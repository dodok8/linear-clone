use super::Issue;

#[allow(non_camel_case_types, non_snake_case)]
pub struct Project {
    pub id: necrassrs::Id,
    pub slug: String,
    pub name: String,
    pub description: String,
}

impl necrassrs::Resolver<crate::generated::fields::Project::issues, crate::AppContext>
    for self::Project
{
    type Output = necrassrs::relay::Connection<self::Issue>;

    async fn resolve(
        &self,
        _context: &crate::AppContext,
        _args: crate::generated::types::Project::issues::Args,
    ) -> Result<Self::Output, necrassrs::ResolverError> {
        ::core::unimplemented!()
    }
}
