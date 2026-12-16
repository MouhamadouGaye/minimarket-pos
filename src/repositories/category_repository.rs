use sqlx::{PgPool, Row};

use crate::models::category::Category;

// Récupérer les catégories actives
pub async fn get_all(pool: &PgPool) -> Result<Vec<Category>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT id, name
        FROM categories
        WHERE is_active = TRUE
        ORDER BY name ASC
        "#,
    )
    .fetch_all(pool)
    .await?;

    let mut categories = Vec::new();

    for row in rows {
        categories.push(Category {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
        });
    }

    Ok(categories)
}

// Ajouter une catégorie
pub async fn create(pool: &PgPool, name: &str) -> Result<(), sqlx::Error> {
    sqlx::query(
        r#"
        INSERT INTO categories (name)
        VALUES ($1)
        "#,
    )
    .bind(name)
    .execute(pool)
    .await?;

    Ok(())
}
