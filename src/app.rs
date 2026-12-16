// // // use eframe::egui;

// // // use crate::models::product::Product;
// // // use crate::services::product_service::get_demo_products;

// // // pub struct MiniMarketApp {
// // //     products: Vec<Product>,
// // //     search: String,
// // //     selected_category: String,
// // // }

// // // impl MiniMarketApp {
// // //     pub fn new() -> Self {
// // //         Self {
// // //             products: get_demo_products(),
// // //             search: String::new(),
// // //             selected_category: String::from("Toutes"),
// // //         }
// // //     }
// // // }

// // // impl eframe::App for MiniMarketApp {
// // //     fn ui(
// // //         &mut self,
// // //         ui: &mut egui::Ui,
// // //         _frame: &mut eframe::Frame,
// // //     ) {
// // //         ui.heading("MiniMarket POS");
// // //         ui.label("Gestion des produits");
// // //         ui.separator();

// // //         // Barre de recherche
// // //         ui.horizontal(|ui| {
// // //             ui.label("Rechercher :");
// // //             ui.text_edit_singleline(&mut self.search);
// // //         });

// // //         ui.add_space(10.0);

// // //         // Filtre par catégorie
// // //         ui.horizontal(|ui| {
// // //             ui.label("Catégorie :");

// // //             egui::ComboBox::from_id_salt("category_filter")
// // //                 .selected_text(&self.selected_category)
// // //                 .show_ui(ui, |ui| {
// // //                     ui.selectable_value(
// // //                         &mut self.selected_category,
// // //                         String::from("Toutes"),
// // //                         "Toutes",
// // //                     );

// // //                     ui.selectable_value(
// // //                         &mut self.selected_category,
// // //                         String::from("Boissons"),
// // //                         "Boissons",
// // //                     );

// // //                     ui.selectable_value(
// // //                         &mut self.selected_category,
// // //                         String::from("Épicerie"),
// // //                         "Épicerie",
// // //                     );

// // //                     ui.selectable_value(
// // //                         &mut self.selected_category,
// // //                         String::from("Produits frais"),
// // //                         "Produits frais",
// // //                     );

// // //                     ui.selectable_value(
// // //                         &mut self.selected_category,
// // //                         String::from("Hygiène"),
// // //                         "Hygiène",
// // //                     );

// // //                     ui.selectable_value(
// // //                         &mut self.selected_category,
// // //                         String::from("Entretien"),
// // //                         "Entretien",
// // //                     );
// // //                 });
// // //         });

// // //         ui.separator();

// // //         // Statistiques
// // //         ui.horizontal(|ui| {
// // //             ui.label(format!(
// // //                 "Nombre total de produits : {}",
// // //                 self.products.len()
// // //             ));

// // //             ui.separator();

// // //             let total_stock: i32 =
// // //                 self.products.iter().map(|p| p.stock).sum();

// // //             ui.label(format!("Stock total : {}", total_stock));
// // //         });

// // //         ui.add_space(10.0);

// // //         // Tableau des produits
// // //         egui::Grid::new("products_table")
// // //             .striped(true)
// // //             .show(ui, |ui| {
// // //                 ui.strong("Référence");
// // //                 ui.strong("Nom");
// // //                 ui.strong("Catégorie");
// // //                 ui.strong("Prix");
// // //                 ui.strong("Stock");
// // //                 ui.end_row();

// // //                 for product in &self.products {
// // //                     let matches_search =
// // //                         product.name.to_lowercase()
// // //                             .contains(&self.search.to_lowercase())
// // //                         || product.reference.to_lowercase()
// // //                             .contains(&self.search.to_lowercase());

// // //                     let matches_category =
// // //                         self.selected_category == "Toutes"
// // //                         || product.category == self.selected_category;

// // //                     if matches_search && matches_category {
// // //                         ui.label(&product.reference);
// // //                         ui.label(&product.name);
// // //                         ui.label(&product.category);
// // //                         ui.label(format!("{:.2} €", product.price));
// // //                         ui.label(product.stock.to_string());
// // //                         ui.end_row();
// // //                     }
// // //                 }
// // //             });
// // //     }
// // // }

// // use eframe::egui;

// // use crate::models::product::Product;
// // use crate::services::product_service::get_demo_products;

// // pub struct MiniMarketApp {
// //     products: Vec<Product>,
// //     search: String,
// //     selected_category: String,

// //     new_product_name: String,
// //     new_product_price: String,
// //     new_product_stock: String,

// //     editing_product_id: Option<i32>,
// // }

// // impl MiniMarketApp {
// //     pub fn new() -> Self {
// //         Self {
// //             products: get_demo_products(),
// //             search: String::new(),
// //             selected_category: String::from("Toutes"),

// //             new_product_name: String::new(),
// //             new_product_price: String::new(),
// //             new_product_stock: String::new(),

// //             editing_product_id: None,
// //         }
// //     }

// //     fn add_product(&mut self) {
// //         let name = self.new_product_name.trim().to_string();

// //         let price = self.new_product_price.trim().parse::<f64>();
// //         let stock = self.new_product_stock.trim().parse::<i32>();

// //         if name.is_empty() {
// //             return;
// //         }

// //         if let (Ok(price), Ok(stock)) = (price, stock) {
// //             if price < 0.0 || stock < 0 {
// //                 return;
// //             }

// //             let next_id = self.products
// //                 .iter()
// //                 .map(|product| product.id)
// //                 .max()
// //                 .unwrap_or(0) + 1;

// //             let product = Product {
// //                 id: next_id,
// //                 reference: format!("PROD{:03}", next_id),
// //                 name,
// //                 category: self.selected_category.clone(),
// //                 price,
// //                 stock,
// //             };

// //             self.products.push(product);

// //             self.new_product_name.clear();
// //             self.new_product_price.clear();
// //             self.new_product_stock.clear();
// //         }
// //     }

// //     fn delete_product(&mut self, id: i32) {
// //         self.products.retain(|product| product.id != id);
// //     }

// //     fn update_product(&mut self) {
// //         let Some(id) = self.editing_product_id else {
// //             return;
// //         };

// //         let name = self.new_product_name.trim().to_string();
// //         let price = self.new_product_price.trim().parse::<f64>();
// //         let stock = self.new_product_stock.trim().parse::<i32>();

// //         if name.is_empty() {
// //             return;
// //         }

// //         if let (Ok(price), Ok(stock)) = (price, stock) {
// //             if price < 0.0 || stock < 0 {
// //                 return;
// //             }

// //             if let Some(product) = self.products.iter_mut()
// //                 .find(|product| product.id == id)
// //             {
// //                 product.name = name;
// //                 product.price = price;
// //                 product.stock = stock;
// //             }

// //             self.cancel_edit();
// //         }
// //     }

// //     fn start_edit(&mut self, id: i32) {
// //         if let Some(product) = self.products.iter()
// //             .find(|product| product.id == id)
// //         {
// //             self.new_product_name = product.name.clone();
// //             self.new_product_price = product.price.to_string();
// //             self.new_product_stock = product.stock.to_string();
// //             self.editing_product_id = Some(id);
// //         }
// //     }

// //     fn cancel_edit(&mut self) {
// //         self.editing_product_id = None;
// //         self.new_product_name.clear();
// //         self.new_product_price.clear();
// //         self.new_product_stock.clear();
// //     }
// // }

// // impl eframe::App for MiniMarketApp {
// //     fn ui(
// //         &mut self,
// //         ui: &mut egui::Ui,
// //         _frame: &mut eframe::Frame,
// //     ) {
// //         ui.heading("MiniMarket POS");
// //         ui.label("Gestion des produits");
// //         ui.separator();

// //         // Formulaire d'ajout ou de modification
// //         let is_editing = self.editing_product_id.is_some();

// //         ui.heading(if is_editing {
// //             "Modifier un produit"
// //         } else {
// //             "Ajouter un produit"
// //         });

// //         ui.label("Nom du produit");
// //         ui.text_edit_singleline(&mut self.new_product_name);

// //         ui.label("Prix");
// //         ui.text_edit_singleline(&mut self.new_product_price);

// //         ui.label("Stock");
// //         ui.text_edit_singleline(&mut self.new_product_stock);

// //         ui.horizontal(|ui| {
// //             if is_editing {
// //                 if ui.button("Enregistrer les modifications").clicked() {
// //                     self.update_product();
// //                 }

// //                 if ui.button("Annuler").clicked() {
// //                     self.cancel_edit();
// //                 }
// //             } else if ui.button("Ajouter le produit").clicked() {
// //                 self.add_product();
// //             }
// //         });

// //         ui.separator();

// //         // Recherche
// //         ui.horizontal(|ui| {
// //             ui.label("Rechercher :");
// //             ui.text_edit_singleline(&mut self.search);
// //         });

// //         ui.separator();

// //         ui.heading("Liste des produits");

// //         ui.label(format!(
// //             "Nombre de produits : {}",
// //             self.products.len()
// //         ));

// //         let mut product_to_delete = None;
// //         let mut product_to_edit = None;

// //         egui::Grid::new("products_table")
// //             .striped(true)
// //             .show(ui, |ui| {
// //                 ui.strong("Référence");
// //                 ui.strong("Nom");
// //                 ui.strong("Catégorie");
// //                 ui.strong("Prix");
// //                 ui.strong("Stock");
// //                 ui.strong("Actions");
// //                 ui.end_row();

// //                 for product in &self.products {
// //                     let matches_search =
// //                         product.name.to_lowercase()
// //                             .contains(&self.search.to_lowercase())
// //                         || product.reference.to_lowercase()
// //                             .contains(&self.search.to_lowercase());

// //                     if matches_search {
// //                         ui.label(&product.reference);
// //                         ui.label(&product.name);
// //                         ui.label(&product.category);
// //                         ui.label(format!("{:.2} €", product.price));
// //                         ui.label(product.stock.to_string());

// //                         ui.horizontal(|ui| {
// //                             if ui.button("Modifier").clicked() {
// //                                 product_to_edit = Some(product.id);
// //                             }

// //                             if ui.button("Supprimer").clicked() {
// //                                 product_to_delete = Some(product.id);
// //                             }
// //                         });

// //                         ui.end_row();
// //                     }
// //                 }
// //             });

// //         if let Some(id) = product_to_edit {
// //             self.start_edit(id);
// //         }

// //         if let Some(id) = product_to_delete {
// //             self.delete_product(id);

// //             if self.editing_product_id == Some(id) {
// //                 self.cancel_edit();
// //             }
// //         }
// //     }
// // }

// use eframe::egui;

// use crate::models::category::Category;
// use crate::models::product::Product;

// use crate::services::category_service::get_demo_categories;
// use crate::services::product_service::get_demo_products;

// pub struct MiniMarketApp {
//     products: Vec<Product>,
//     categories: Vec<Category>,

//     search: String,
//     filter_category_id: Option<i32>,

//     new_product_name: String,
//     new_product_price: String,
//     new_product_stock: String,
//     form_category_id: i32,

//     new_category_name: String,

//     editing_product_id: Option<i32>,
// }

// impl MiniMarketApp {
//     pub fn new() -> Self {
//         Self {
//             products: get_demo_products(),
//             categories: get_demo_categories(),

//             search: String::new(),
//             filter_category_id: None,

//             new_product_name: String::new(),
//             new_product_price: String::new(),
//             new_product_stock: String::new(),
//             form_category_id: 1,

//             new_category_name: String::new(),

//             editing_product_id: None,
//         }
//     }

//     fn add_category(&mut self) {
//         let name = self.new_category_name.trim().to_string();

//         if name.is_empty() {
//             return;
//         }

//         let already_exists = self
//             .categories
//             .iter()
//             .any(|category| category.name.eq_ignore_ascii_case(&name));

//         if already_exists {
//             return;
//         }

//         let next_id = self
//             .categories
//             .iter()
//             .map(|category| category.id)
//             .max()
//             .unwrap_or(0)
//             + 1;

//         self.categories.push(Category { id: next_id, name });

//         self.new_category_name.clear();
//     }

//     fn add_product(&mut self) {
//         let name = self.new_product_name.trim().to_string();
//         let price = self.new_product_price.trim().parse::<f64>();
//         let stock = self.new_product_stock.trim().parse::<i32>();

//         if name.is_empty() {
//             return;
//         }

//         if let (Ok(price), Ok(stock)) = (price, stock) {
//             if !price.is_finite() || price < 0.0 || stock < 0 {
//                 return;
//             }

//             let category_exists = self
//                 .categories
//                 .iter()
//                 .any(|c| c.id == self.form_category_id);

//             if !category_exists {
//                 return;
//             }

//             let next_id = self.products.iter().map(|p| p.id).max().unwrap_or(0) + 1;

//             self.products.push(Product {
//                 id: next_id,
//                 reference: format!("PROD{:03}", next_id),
//                 name,
//                 category_id: self.form_category_id,
//                 price,
//                 stock,
//             });

//             self.cancel_edit();
//         }
//     }

//     fn start_edit(&mut self, id: i32) {
//         if let Some(product) = self.products.iter().find(|p| p.id == id) {
//             self.new_product_name = product.name.clone();
//             self.new_product_price = product.price.to_string();
//             self.new_product_stock = product.stock.to_string();
//             self.form_category_id = product.category_id;
//             self.editing_product_id = Some(id);
//         }
//     }

//     fn update_product(&mut self) {
//         let Some(id) = self.editing_product_id else {
//             return;
//         };

//         let name = self.new_product_name.trim().to_string();
//         let price = self.new_product_price.trim().parse::<f64>();
//         let stock = self.new_product_stock.trim().parse::<i32>();

//         if name.is_empty() {
//             return;
//         }

//         if let (Ok(price), Ok(stock)) = (price, stock) {
//             if !price.is_finite() || price < 0.0 || stock < 0 {
//                 return;
//             }

//             if !self
//                 .categories
//                 .iter()
//                 .any(|c| c.id == self.form_category_id)
//             {
//                 return;
//             }

//             if let Some(product) = self.products.iter_mut().find(|p| p.id == id) {
//                 product.name = name;
//                 product.price = price;
//                 product.stock = stock;
//                 product.category_id = self.form_category_id;
//             }

//             self.cancel_edit();
//         }
//     }

//     fn delete_product(&mut self, id: i32) {
//         self.products.retain(|p| p.id != id);
//     }

//     fn cancel_edit(&mut self) {
//         self.editing_product_id = None;
//         self.new_product_name.clear();
//         self.new_product_price.clear();
//         self.new_product_stock.clear();
//     }

//     fn category_name(&self, id: i32) -> &str {
//         self.categories
//             .iter()
//             .find(|c| c.id == id)
//             .map(|c| c.name.as_str())
//             .unwrap_or("Inconnue")
//     }
// }

// impl eframe::App for MiniMarketApp {
//     fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
//         ui.heading("MiniMarket POS");
//         ui.label("Gestion des produits et catégories");
//         ui.separator();

//         // Formulaire produit
//         let is_editing = self.editing_product_id.is_some();

//         ui.heading(if is_editing {
//             "Modifier un produit"
//         } else {
//             "Ajouter un produit"
//         });

//         ui.label("Nom du produit");
//         ui.text_edit_singleline(&mut self.new_product_name);

//         ui.label("Prix");
//         ui.text_edit_singleline(&mut self.new_product_price);

//         ui.label("Stock");
//         ui.text_edit_singleline(&mut self.new_product_stock);

//         ui.label("Catégorie");

//         let categories = self.categories.clone();

//         egui::ComboBox::from_id_salt("product_category")
//             .selected_text(self.category_name(self.form_category_id))
//             .show_ui(ui, |ui| {
//                 for category in &categories {
//                     ui.selectable_value(&mut self.form_category_id, category.id, &category.name);
//                 }
//             });

//         ui.horizontal(|ui| {
//             if is_editing {
//                 if ui.button("Enregistrer").clicked() {
//                     self.update_product();
//                 }

//                 if ui.button("Annuler").clicked() {
//                     self.cancel_edit();
//                 }
//             } else if ui.button("Ajouter le produit").clicked() {
//                 self.add_product();
//             }
//         });

//         ui.separator();

//         // Ajouter une catégorie
//         ui.heading("Nouvelle catégorie");

//         ui.horizontal(|ui| {
//             ui.text_edit_singleline(&mut self.new_category_name);

//             if ui.button("Ajouter catégorie").clicked() {
//                 self.add_category();
//             }
//         });

//         ui.label(format!("Nombre de catégories : {}", self.categories.len()));

//         ui.separator();

//         // Recherche et filtre
//         ui.heading("Catalogue des produits");

//         ui.horizontal(|ui| {
//             ui.label("Recherche :");
//             ui.text_edit_singleline(&mut self.search);
//         });

//         egui::ComboBox::from_id_salt("filter_category")
//             .selected_text(
//                 self.filter_category_id
//                     .map(|id| self.category_name(id).to_string())
//                     .unwrap_or_else(|| "Toutes les catégories".to_string()),
//             )
//             .show_ui(ui, |ui| {
//                 ui.selectable_value(&mut self.filter_category_id, None, "Toutes les catégories");

//                 for category in &categories {
//                     ui.selectable_value(
//                         &mut self.filter_category_id,
//                         Some(category.id),
//                         &category.name,
//                     );
//                 }
//             });

//         ui.label(format!(
//             "Nombre total de produits : {}",
//             self.products.len()
//         ));

//         ui.separator();

//         let mut product_to_edit = None;
//         let mut product_to_delete = None;

//         egui::ScrollArea::vertical().show(ui, |ui| {
//             egui::Grid::new("products_table")
//                 .striped(true)
//                 .show(ui, |ui| {
//                     ui.strong("Référence");
//                     ui.strong("Nom");
//                     ui.strong("Catégorie");
//                     ui.strong("Prix");
//                     ui.strong("Stock");
//                     ui.strong("Actions");
//                     ui.end_row();

//                     for product in &self.products {
//                         let matches_search = product
//                             .name
//                             .to_lowercase()
//                             .contains(&self.search.to_lowercase())
//                             || product
//                                 .reference
//                                 .to_lowercase()
//                                 .contains(&self.search.to_lowercase());

//                         let matches_category = self
//                             .filter_category_id
//                             .map(|id| product.category_id == id)
//                             .unwrap_or(true);

//                         if matches_search && matches_category {
//                             ui.label(&product.reference);
//                             ui.label(&product.name);
//                             ui.label(self.category_name(product.category_id));
//                             ui.label(format!("{:.2} €", product.price));
//                             ui.label(product.stock.to_string());

//                             ui.horizontal(|ui| {
//                                 if ui.button("Modifier").clicked() {
//                                     product_to_edit = Some(product.id);
//                                 }

//                                 if ui.button("Supprimer").clicked() {
//                                     product_to_delete = Some(product.id);
//                                 }
//                             });

//                             ui.end_row();
//                         }
//                     }
//                 });
//         });

//         if let Some(id) = product_to_edit {
//             self.start_edit(id);
//         }

//         if let Some(id) = product_to_delete {
//             self.delete_product(id);

//             if self.editing_product_id == Some(id) {
//                 self.cancel_edit();
//             }
//         }
//     }
// }
use eframe::egui;
use sqlx::PgPool;
use tokio::runtime::Handle;

use crate::models::category::Category;
use crate::models::product::Product;
use crate::services::category_service;
use crate::services::product_service;

pub struct MiniMarketApp {
    pool: PgPool,
    runtime: Handle,

    products: Vec<Product>,
    categories: Vec<Category>,

    search: String,
    filter_category_id: Option<i32>,

    new_product_name: String,
    new_product_price: String,
    new_product_stock: String,
    form_category_id: i32,

    new_category_name: String,

    editing_product_id: Option<i32>,

    status_message: String,
}

impl MiniMarketApp {
    pub fn new(pool: PgPool, runtime: Handle) -> anyhow::Result<Self> {
        // Charger les produits depuis PostgreSQL
        let products = runtime.block_on(product_service::get_products(&pool))?;

        // Charger les catégories depuis PostgreSQL
        let categories = runtime.block_on(category_service::get_categories(&pool))?;

        let form_category_id = categories.first().map(|category| category.id).unwrap_or(0);

        Ok(Self {
            pool,
            runtime,
            products,
            categories,

            search: String::new(),
            filter_category_id: None,

            new_product_name: String::new(),
            new_product_price: String::new(),
            new_product_stock: String::new(),
            form_category_id,

            new_category_name: String::new(),

            editing_product_id: None,

            status_message: String::new(),
        })
    }

    // Recharger les produits
    fn reload_products(&mut self) {
        match self
            .runtime
            .block_on(product_service::get_products(&self.pool))
        {
            Ok(products) => {
                self.products = products;
            }
            Err(error) => {
                self.status_message = format!("Erreur de chargement des produits : {error}");
            }
        }
    }

    // Recharger les catégories
    fn reload_categories(&mut self) {
        match self
            .runtime
            .block_on(category_service::get_categories(&self.pool))
        {
            Ok(categories) => {
                self.categories = categories;

                if !self
                    .categories
                    .iter()
                    .any(|category| category.id == self.form_category_id)
                {
                    self.form_category_id = self
                        .categories
                        .first()
                        .map(|category| category.id)
                        .unwrap_or(0);
                }
            }
            Err(error) => {
                self.status_message = format!("Erreur de chargement des catégories : {error}");
            }
        }
    }

    // Ajouter une catégorie
    fn add_category(&mut self) {
        let name = self.new_category_name.trim().to_string();

        if name.is_empty() {
            self.status_message = "Le nom de la catégorie est obligatoire.".to_string();
            return;
        }

        let already_exists = self
            .categories
            .iter()
            .any(|category| category.name.eq_ignore_ascii_case(&name));

        if already_exists {
            self.status_message = "Cette catégorie existe déjà.".to_string();
            return;
        }

        match self
            .runtime
            .block_on(category_service::create_category(&self.pool, &name))
        {
            Ok(()) => {
                self.new_category_name.clear();
                self.reload_categories();
                self.status_message = "Catégorie ajoutée avec succès !".to_string();
            }
            Err(error) => {
                self.status_message = format!("Erreur lors de l'ajout : {error}");
            }
        }
    }

    // Ajouter un produit
    fn add_product(&mut self) {
        let name = self.new_product_name.trim().to_string();

        let price = self.new_product_price.trim().parse::<f64>();
        let stock = self.new_product_stock.trim().parse::<i32>();

        if name.is_empty() {
            self.status_message = "Le nom du produit est obligatoire.".to_string();
            return;
        }

        let (Ok(price), Ok(stock)) = (price, stock) else {
            self.status_message = "Prix ou stock invalide.".to_string();
            return;
        };

        if !price.is_finite() || price < 0.0 || stock < 0 {
            self.status_message = "Le prix et le stock doivent être positifs.".to_string();
            return;
        }

        if !self
            .categories
            .iter()
            .any(|category| category.id == self.form_category_id)
        {
            self.status_message = "Sélectionne une catégorie valide.".to_string();
            return;
        }

        match self.runtime.block_on(product_service::create_product(
            &self.pool,
            &name,
            self.form_category_id,
            price,
            stock,
        )) {
            Ok(()) => {
                self.cancel_edit();
                self.reload_products();
                self.status_message = "Produit ajouté avec succès !".to_string();
            }
            Err(error) => {
                self.status_message = format!("Erreur lors de l'ajout : {error}");
            }
        }
    }

    // Préparer la modification
    fn start_edit(&mut self, id: i32) {
        if let Some(product) = self.products.iter().find(|product| product.id == id) {
            self.new_product_name = product.name.clone();
            self.new_product_price = product.price.to_string();
            self.new_product_stock = product.stock.to_string();
            self.form_category_id = product.category_id;
            self.editing_product_id = Some(id);
            self.status_message.clear();
        }
    }

    // Enregistrer la modification
    fn update_product(&mut self) {
        let Some(id) = self.editing_product_id else {
            return;
        };

        let name = self.new_product_name.trim().to_string();

        let price = self.new_product_price.trim().parse::<f64>();
        let stock = self.new_product_stock.trim().parse::<i32>();

        if name.is_empty() {
            self.status_message = "Le nom du produit est obligatoire.".to_string();
            return;
        }

        let (Ok(price), Ok(stock)) = (price, stock) else {
            self.status_message = "Prix ou stock invalide.".to_string();
            return;
        };

        if !price.is_finite() || price < 0.0 || stock < 0 {
            self.status_message = "Le prix et le stock doivent être positifs.".to_string();
            return;
        }

        match self.runtime.block_on(product_service::update_product(
            &self.pool,
            id,
            &name,
            self.form_category_id,
            price,
            stock,
        )) {
            Ok(()) => {
                self.cancel_edit();
                self.reload_products();
                self.status_message = "Produit modifié avec succès !".to_string();
            }
            Err(error) => {
                self.status_message = format!("Erreur lors de la modification : {error}");
            }
        }
    }

    // Supprimer un produit du catalogue
    fn delete_product(&mut self, id: i32) {
        match self
            .runtime
            .block_on(product_service::delete_product(&self.pool, id))
        {
            Ok(()) => {
                self.reload_products();

                if self.editing_product_id == Some(id) {
                    self.cancel_edit();
                }

                self.status_message = "Produit retiré du catalogue.".to_string();
            }
            Err(error) => {
                self.status_message = format!("Erreur lors de la suppression : {error}");
            }
        }
    }

    fn cancel_edit(&mut self) {
        self.editing_product_id = None;
        self.new_product_name.clear();
        self.new_product_price.clear();
        self.new_product_stock.clear();
    }

    fn category_name(&self, id: i32) -> &str {
        self.categories
            .iter()
            .find(|category| category.id == id)
            .map(|category| category.name.as_str())
            .unwrap_or("Inconnue")
    }
}

impl eframe::App for MiniMarketApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        ui.heading("MiniMarket POS");
        ui.label("Gestion des produits et catégories");
        ui.separator();

        // Message de résultat
        if !self.status_message.is_empty() {
            ui.label(&self.status_message);
            ui.separator();
        }

        // Formulaire produit
        let is_editing = self.editing_product_id.is_some();

        ui.heading(if is_editing {
            "Modifier un produit"
        } else {
            "Ajouter un produit"
        });

        ui.label("Nom du produit");
        ui.text_edit_singleline(&mut self.new_product_name);

        ui.label("Prix");
        ui.text_edit_singleline(&mut self.new_product_price);

        ui.label("Stock");
        ui.text_edit_singleline(&mut self.new_product_stock);

        ui.label("Catégorie");

        let categories = self.categories.clone();

        egui::ComboBox::from_id_salt("product_category")
            .selected_text(self.category_name(self.form_category_id))
            .show_ui(ui, |ui| {
                for category in &categories {
                    ui.selectable_value(&mut self.form_category_id, category.id, &category.name);
                }
            });

        ui.horizontal(|ui| {
            if is_editing {
                if ui.button("Enregistrer").clicked() {
                    self.update_product();
                }

                if ui.button("Annuler").clicked() {
                    self.cancel_edit();
                }
            } else if ui.button("Ajouter le produit").clicked() {
                self.add_product();
            }
        });

        ui.separator();

        // Ajouter une catégorie
        ui.heading("Nouvelle catégorie");

        ui.horizontal(|ui| {
            ui.text_edit_singleline(&mut self.new_category_name);

            if ui.button("Ajouter catégorie").clicked() {
                self.add_category();
            }
        });

        ui.label(format!("Nombre de catégories : {}", self.categories.len()));

        ui.separator();

        // Recherche et filtre
        ui.heading("Catalogue des produits");

        ui.horizontal(|ui| {
            ui.label("Recherche :");
            ui.text_edit_singleline(&mut self.search);
        });

        egui::ComboBox::from_id_salt("filter_category")
            .selected_text(
                self.filter_category_id
                    .map(|id| self.category_name(id).to_string())
                    .unwrap_or_else(|| "Toutes les catégories".to_string()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.filter_category_id, None, "Toutes les catégories");

                for category in &categories {
                    ui.selectable_value(
                        &mut self.filter_category_id,
                        Some(category.id),
                        &category.name,
                    );
                }
            });

        ui.label(format!(
            "Nombre total de produits : {}",
            self.products.len()
        ));

        ui.separator();

        let mut product_to_edit = None;
        let mut product_to_delete = None;

        let search = self.search.to_lowercase();

        egui::ScrollArea::vertical().show(ui, |ui| {
            egui::Grid::new("products_table")
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Référence");
                    ui.strong("Nom");
                    ui.strong("Catégorie");
                    ui.strong("Prix");
                    ui.strong("Stock");
                    ui.strong("Actions");
                    ui.end_row();

                    for product in &self.products {
                        let matches_search = product.name.to_lowercase().contains(&search)
                            || product.reference.to_lowercase().contains(&search);

                        let matches_category = self
                            .filter_category_id
                            .map(|id| product.category_id == id)
                            .unwrap_or(true);

                        if matches_search && matches_category {
                            ui.label(&product.reference);
                            ui.label(&product.name);
                            ui.label(self.category_name(product.category_id));
                            ui.label(format!("{:.2} €", product.price));
                            ui.label(product.stock.to_string());

                            ui.horizontal(|ui| {
                                if ui.button("Modifier").clicked() {
                                    product_to_edit = Some(product.id);
                                }

                                if ui.button("Supprimer").clicked() {
                                    product_to_delete = Some(product.id);
                                }
                            });

                            ui.end_row();
                        }
                    }
                });
        });

        if let Some(id) = product_to_edit {
            self.start_edit(id);
        }

        if let Some(id) = product_to_delete {
            self.delete_product(id);
        }
    }
}
