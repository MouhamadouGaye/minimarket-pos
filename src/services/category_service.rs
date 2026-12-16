// use crate::models::category::Category;

// pub fn get_demo_categories() -> Vec<Category> {
//     vec![
//         Category {
//             id: 1,
//             name: String::from("Boissons"),
//         },
//         Category {
//             id: 2,
//             name: String::from("Épicerie"),
//         },
//         Category {
//             id: 3,
//             name: String::from("Produits frais"),
//         },
//         Category {
//             id: 4,
//             name: String::from("Hygiène"),
//         },
//         Category {
//             id: 5,
//             name: String::from("Entretien"),
//         },
//     ]
// }
use sqlx::PgPool;

use crate::models::category::Category;
use crate::repositories::category_repository;

pub async fn get_categories(pool: &PgPool) -> Result<Vec<Category>, sqlx::Error> {
    category_repository::get_all(pool).await
}

pub async fn create_category(pool: &PgPool, name: &str) -> Result<(), sqlx::Error> {
    category_repository::create(pool, name).await
}
