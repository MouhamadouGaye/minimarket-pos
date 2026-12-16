// use crate::models::product::Product;

// pub fn get_demo_products() -> Vec<Product> {
//     vec![
//         Product {
//             id: 1,
//             reference: String::from("BOI001"),
//             name: String::from("Eau minérale 1,5 L"),
//             category_id: 1,
//             price: 0.80,
//             stock: 50,
//         },
//         Product {
//             id: 2,
//             reference: String::from("BOI002"),
//             name: String::from("Soda cola 1,5 L"),
//             category_id: 1,
//             price: 2.00,
//             stock: 30,
//         },
//         Product {
//             id: 3,
//             reference: String::from("BOI003"),
//             name: String::from("Jus d'orange 1 L"),
//             category_id: 1,
//             price: 1.75,
//             stock: 20,
//         },
//         Product {
//             id: 4,
//             reference: String::from("EPI001"),
//             name: String::from("Riz 1 kg"),
//             category_id: 2,
//             price: 2.20,
//             stock: 40,
//         },
//         Product {
//             id: 5,
//             reference: String::from("EPI002"),
//             name: String::from("Spaghetti 500 g"),
//             category_id: 2,
//             price: 1.20,
//             stock: 35,
//         },
//         Product {
//             id: 6,
//             reference: String::from("EPI003"),
//             name: String::from("Sucre 1 kg"),
//             category_id: 2,
//             price: 1.50,
//             stock: 25,
//         },
//         Product {
//             id: 7,
//             reference: String::from("FRA001"),
//             name: String::from("Lait demi-écrémé 1 L"),
//             category_id: 3,
//             price: 1.15,
//             stock: 24,
//         },
//         Product {
//             id: 8,
//             reference: String::from("FRA002"),
//             name: String::from("Beurre 250 g"),
//             category_id: 3,
//             price: 2.50,
//             stock: 15,
//         },
//         Product {
//             id: 9,
//             reference: String::from("HYG001"),
//             name: String::from("Savon liquide"),
//             category_id: 4,
//             price: 2.90,
//             stock: 18,
//         },
//         Product {
//             id: 10,
//             reference: String::from("ENT001"),
//             name: String::from("Lessive liquide"),
//             category_id: 5,
//             price: 6.50,
//             stock: 12,
//         },
//     ]
// }
use sqlx::PgPool;

use crate::models::product::Product;
use crate::repositories::product_repository;

pub async fn get_products(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
    product_repository::get_all(pool).await
}

pub async fn create_product(
    pool: &PgPool,
    name: &str,
    category_id: i32,
    price: f64,
    stock: i32,
) -> Result<(), sqlx::Error> {
    let reference = format!(
        "PROD-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );

    product_repository::create(pool, &reference, name, category_id, price, stock).await
}

pub async fn update_product(
    pool: &PgPool,
    id: i32,
    name: String,
    category_id: i32,
    price: f64,
    stock: i32,
) -> Result<(), sqlx::Error> {
    product_repository::update(pool, id, name, category_id, price, stock).await
}

pub async fn delete_product(pool: &PgPool, id: i32) -> Result<(), sqlx::Error> {
    product_repository::delete(pool, id).await
}
