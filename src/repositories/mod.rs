pub mod product_repository;
use sqlx::{PgPool, Row};

use crate::models::product::Product;

pub async fn get_all(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT
            id,
            reference,
            name,
            category_id,
            price::DOUBLE PRECISION AS price,
            stock
        FROM products
        WHERE is_active = TRUE
        ORDER BY name ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut products = Vec::new();

    for row in rows {
        products.push(Product {
            id: row.try_get("id")?,
            reference: row.try_get("reference")?,
            name: row.try_get("name")?,
            category_id: row.try_get("category_id")?,
            price: row.try_get("price")?,
            stock: row.try_get("stock")?,
        });
    }

    Ok(products)
}
