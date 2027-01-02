#[allow(non_camel_case_types, non_snake_case)]
pub struct User {
    pub id: necrassrs::Id,
    pub email: String,
    pub name: String,
    pub avatarUrl: Option<String>,
}
