use crate::models::category::Category;

pub fn get_demo_categories() -> Vec<Category> {
    vec![
        Category {
            id: 1,
            name: String::from("Boissons"),
        },
        Category {
            id: 2,
            name: String::from("Épicerie"),
        },
        Category {
            id: 3,
            name: String::from("Produits frais"),
        },
        Category {
            id: 4,
            name: String::from("Hygiène"),
        },
        Category {
            id: 5,
            name: String::from("Entretien"),
        },
    ]
}
