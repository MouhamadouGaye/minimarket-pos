use sqlx::{PgPool, Row};

use crate::models::supplier::Supplier;

pub async fn get_all(pool: &PgPool) -> Result<Vec<Supplier>, sqlx::Error> {
    let rows = sqlx::query(
        "SELECT id, name, contact_person, phone, email,
                address, tax_number, notes
         FROM suppliers
         WHERE is_active = TRUE
         ORDER BY name",
    )
    .fetch_all(pool)
    .await?;

    let mut suppliers = Vec::new();

    for row in rows {
        suppliers.push(Supplier {
            id: row.try_get("id")?,
            name: row.try_get("name")?,
            contact_person: row.try_get("contact_person")?,
            phone: row.try_get("phone")?,
            email: row.try_get("email")?,
            address: row.try_get("address")?,
            tax_number: row.try_get("tax_number")?,
            notes: row.try_get("notes")?,
        });
    }

    Ok(suppliers)
}

pub async fn create(pool: &PgPool, supplier: &Supplier) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO suppliers
            (name, contact_person, phone, email, address, tax_number, notes)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&supplier.name)
    .bind(&supplier.contact_person)
    .bind(&supplier.phone)
    .bind(&supplier.email)
    .bind(&supplier.address)
    .bind(&supplier.tax_number)
    .bind(&supplier.notes)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn update(pool: &PgPool, supplier: &Supplier) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE suppliers
         SET name = $1,
             contact_person = $2,
             phone = $3,
             email = $4,
             address = $5,
             tax_number = $6,
             notes = $7,
             updated_at = NOW()
         WHERE id = $8 AND is_active = TRUE",
    )
    .bind(&supplier.name)
    .bind(&supplier.contact_person)
    .bind(&supplier.phone)
    .bind(&supplier.email)
    .bind(&supplier.address)
    .bind(&supplier.tax_number)
    .bind(&supplier.notes)
    .bind(supplier.id)
    .execute(pool)
    .await?;

    Ok(())
}

pub async fn delete(pool: &PgPool, id: i32) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE suppliers
         SET is_active = FALSE,
             updated_at = NOW()
         WHERE id = $1",
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}
