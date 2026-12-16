

#[derive(Clone)]
pub struct Product {
    pub id: i32,
    pub reference: String,
    pub name: String,
    pub category_id: i32,
    pub price: f64,
    pub stock: i32,
}
