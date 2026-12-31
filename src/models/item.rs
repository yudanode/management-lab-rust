use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct Item {
    pub id: i64,
    pub code: String,
    pub name: String,
    pub stock: i32,
    pub description: Option<String>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}