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
    new_product_category_id: i32,

    new_category_name: String,

    editing_product_id: Option<i32>,

    status_message: String,
}

impl MiniMarketApp {
    pub fn new(pool: PgPool, runtime: Handle) -> anyhow::Result<Self> {
        let categories = runtime.block_on(category_service::get_categories(&pool))?;

        let products = runtime.block_on(product_service::get_products(&pool))?;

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
            new_product_category_id: 0,
            new_category_name: String::new(),
            editing_product_id: None,
            status_message: String::from("Connexion à PostgreSQL réussie"),
        })
    }

    fn reload_products(&mut self) {
        match self
            .runtime
            .block_on(product_service::get_products(&self.pool))
        {
            Ok(products) => self.products = products,
            Err(error) => {
                self.status_message = format!("Erreur : {error}");
            }
        }
    }

    fn reload_categories(&mut self) {
        match self
            .runtime
            .block_on(category_service::get_categories(&self.pool))
        {
            Ok(categories) => self.categories = categories,
            Err(error) => {
                self.status_message = format!("Erreur : {error}");
            }
        }
    }

    fn add_category(&mut self) {
        let name = self.new_category_name.trim().to_string();

        if name.is_empty() {
            self.status_message = "Le nom de la catégorie est obligatoire".into();
            return;
        }

        match self
            .runtime
            .block_on(category_service::create_category(&self.pool, &name))
        {
            Ok(()) => {
                self.new_category_name.clear();
                self.reload_categories();
                self.status_message = "Catégorie ajoutée avec succès".into();
            }
            Err(error) => {
                self.status_message = format!("Erreur : {error}");
            }
        }
    }

    fn add_product(&mut self) {
        let name = self.new_product_name.trim();

        let price = match self.new_product_price.trim().parse::<f64>() {
            Ok(value) if value >= 0.0 => value,
            _ => {
                self.status_message = "Prix invalide".into();
                return;
            }
        };

        let stock = match self.new_product_stock.trim().parse::<i32>() {
            Ok(value) if value >= 0 => value,

            _ => {
                self.status_message = "Stock invalide".into();
                return;
            }
        };

        if name.is_empty() || self.new_product_category_id == 0 {
            self.status_message = "Complète tous les champs".into();
            return;
        }

        match self.runtime.block_on(product_service::create_product(
            &self.pool,
            name,
            self.new_product_category_id,
            price,
            stock,
        )) {
            Ok(()) => {
                self.new_product_name.clear();
                self.new_product_price.clear();
                self.new_product_stock.clear();
                self.reload_products();
                self.status_message = "Produit enregistré dans PostgreSQL".into();
            }
            Err(error) => {
                self.status_message = format!("Erreur : {error}");
            }
        }
    }

    fn update_product(&mut self, id: i32) {
        let name = self.new_product_name.trim().to_string();

        let price = match self.new_product_price.trim().parse::<f64>() {
            Ok(value) if value >= 0.0 => value,
            _ => {
                self.status_message = "Prix invalide".into();
                return;
            }
        };

        let stock = match self.new_product_stock.trim().parse::<i32>() {
            Ok(value) if value >= 0 => value,
            _ => {
                self.status_message = "Stock invalide".into();
                return;
            }
        };

        if name.is_empty() || self.new_product_category_id == 0 {
            self.status_message = "Complète tous les champs".into();
            return;
        }

        if let Some(mut product) = self
            .products
            .iter()
            .find(|product| product.id == id)
            .cloned()
        {
            product.name = name;
            product.price = price;
            product.stock = stock;
            product.category_id = self.new_product_category_id;

            match self.runtime.block_on(product_service::update_product(
                &self.pool,
                id,
                product.name,
                product.category_id,
                product.price,
                product.stock,
            )) {
                Ok(()) => {
                    self.editing_product_id = None;
                    self.reload_products();
                    self.status_message = "Produit modifié avec succès".into();
                }
                Err(error) => {
                    self.status_message = format!("Erreur : {error}");
                }
            }
        }
    }

    fn delete_product(&mut self, id: i32) {
        match self
            .runtime
            .block_on(product_service::delete_product(&self.pool, id))
        {
            Ok(()) => {
                self.reload_products();
                self.status_message = "Produit désactivé".into();
            }
            Err(error) => {
                self.status_message = format!("Erreur : {error}");
            }
        }
    }
}

impl eframe::App for MiniMarketApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        // egui::CentralPanel::default().show(ui.ctx(), |ui| {
        ui.heading("MiniMarket POS");
        ui.label("Gestion des produits et des catégories");
        ui.separator();

        ui.heading("Catégories");

        ui.horizontal(|ui| {
            ui.label("Nouvelle catégorie :");

            ui.text_edit_singleline(&mut self.new_category_name);

            if ui.button("Ajouter").clicked() {
                self.add_category();
            }
        });

        ui.separator();

        ui.heading("Ajouter un produit");

        ui.horizontal(|ui| {
            ui.label("Nom :");
            ui.text_edit_singleline(&mut self.new_product_name);
        });

        ui.horizontal(|ui| {
            ui.label("Prix :");
            ui.text_edit_singleline(&mut self.new_product_price);
        });

        ui.horizontal(|ui| {
            ui.label("Stock :");
            ui.text_edit_singleline(&mut self.new_product_stock);
        });

        egui::ComboBox::from_label("Catégorie")
            .selected_text(
                self.categories
                    .iter()
                    .find(|category| category.id == self.new_product_category_id)
                    .map(|category| category.name.clone())
                    .unwrap_or_else(|| "Sélectionner".into()),
            )
            .show_ui(ui, |ui| {
                for category in &self.categories {
                    ui.selectable_value(
                        &mut self.new_product_category_id,
                        category.id,
                        &category.name,
                    );
                }
            });

        if ui.button("Enregistrer le produit").clicked() {
            self.add_product();
        }

        ui.separator();

        ui.heading("Liste des produits");

        ui.horizontal(|ui| {
            ui.label("Rechercher :");
            ui.text_edit_singleline(&mut self.search);
        });

        egui::ComboBox::from_label("Filtrer par catégorie")
            .selected_text(
                self.filter_category_id
                    .and_then(|id| self.categories.iter().find(|c| c.id == id))
                    .map(|c| c.name.clone())
                    .unwrap_or_else(|| "Toutes les catégories".into()),
            )
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.filter_category_id, None, "Toutes les catégories");

                for category in &self.categories {
                    ui.selectable_value(
                        &mut self.filter_category_id,
                        Some(category.id),
                        &category.name,
                    );
                }
            });

        ui.separator();

        egui::Grid::new("products_grid")
            .striped(true)
            .show(ui, |ui| {
                ui.strong("Référence");
                ui.strong("Produit");
                ui.strong("Catégorie");
                ui.strong("Prix");
                ui.strong("Stock");
                ui.strong("Actions");
                ui.end_row();

                let filtered_products: Vec<Product> = self
                    .products
                    .iter()
                    .filter(|product| {
                        let matches_search = product
                            .name
                            .to_lowercase()
                            .contains(&self.search.to_lowercase());

                        let matches_category = self
                            .filter_category_id
                            .map(|id| product.category_id == id)
                            .unwrap_or(true);

                        matches_search && matches_category
                    })
                    .cloned()
                    .collect();

                for product in filtered_products {
                    ui.label(&product.reference);
                    ui.label(&product.name);

                    let category_name = self
                        .categories
                        .iter()
                        .find(|category| category.id == product.category_id)
                        .map(|category| category.name.clone())
                        .unwrap_or_else(|| "Inconnue".into());

                    ui.label(category_name);
                    ui.label(format!("{:.2}", product.price));
                    ui.label(product.stock.to_string());

                    ui.horizontal(|ui| {
                        if ui.button("Modifier").clicked() {
                            self.editing_product_id = Some(product.id);
                            self.new_product_name = product.name.clone();
                            self.new_product_price = product.price.to_string();
                            self.new_product_stock = product.stock.to_string();
                            self.new_product_category_id = product.category_id;
                        }

                        if ui.button("Supprimer").clicked() {
                            self.delete_product(product.id);
                        }
                    });

                    ui.end_row();
                }
            });

        if let Some(id) = self.editing_product_id {
            ui.separator();
            ui.heading("Modifier le produit");

            ui.text_edit_singleline(&mut self.new_product_name);
            ui.text_edit_singleline(&mut self.new_product_price);
            ui.text_edit_singleline(&mut self.new_product_stock);

            if ui.button("Enregistrer les modifications").clicked() {
                self.update_product(id);
            }

            if ui.button("Annuler").clicked() {
                self.editing_product_id = None;
            }
        }

        ui.separator();
        ui.label(&self.status_message);
        // });
    }
}
