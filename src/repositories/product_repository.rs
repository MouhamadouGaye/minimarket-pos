// use sqlx::{PgPool, Row};

// use crate::models::product::Product;

// pub async fn get_all(pool: &PgPool) -> Result<Vec<Product>, sqlx::Error> {
//     let rows = sqlx::query(
//         r#"
//         SELECT
//             id,
//             reference,
//             name,
//             category_id,
//             price::DOUBLE PRECISION AS price,
//             stock
//         FROM products
//         WHERE is_active = TRUE
//         ORDER BY name ASC
//         "#,
//     )
//     .fetch_all(pool)
//     .await?;

//     let mut products = Vec::new();

//     for row in rows {
//         products.push(Product {
//             id: row.try_get("id")?,
//             reference: row.try_get("reference")?,
//             name: row.try_get("name")?,
//             category_id: row.try_get("category_id")?,
//             price: row.try_get("price")?,
//             stock: row.try_get("stock")?,
//         });
//     }

//     Ok(products)
// }
use sqlx::{PgPool, Row};

use crate::models::product::Product;

// Récupérer tous les produits actifs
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

// Ajouter un produit
pub async fn create(
    pool: &PgPool,
    reference: &str,
    name: &str,
    category_id: i32,
    price: f64,
    stock: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO products (
            reference,
            name,
            category_id,
            price,
            stock
        )
        VALUES (
            $1,
            $2,
            $3,
            CAST($4 AS NUMERIC(12, 2)),
            $5
        )
        "#,
    )
    .bind(reference)
    .bind(name)
    .bind(category_id)
    .bind(price)
    .bind(stock)
    .execute(pool)
    .await?;

    Ok(())
}

// Modifier un produit
pub async fn update(
    pool: &PgPool,
    id: i32,
    name: String,
    category_id: i32,
    price: f64,
    stock: i32,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE products
        SET
            name = $1,
            category_id = $2,
            price = CAST($3 AS NUMERIC(12, 2)),
            stock = $4,
            updated_at = NOW()
        WHERE id = $5
          AND is_active = TRUE
        "#,
    )
    .bind(name)
    .bind(category_id)
    .bind(price)
    .bind(stock)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

// Désactiver un produit sans effacer son historique
pub async fn delete(pool: &PgPool, id: i32) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        UPDATE products
        SET
            is_active = FALSE,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}
