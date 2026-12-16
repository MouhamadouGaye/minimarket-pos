// // // // // use eframe::egui;

// // // // // struct MiniMarketApp {
// // // // //     counter: i32,
// // // // // }

// // // // // impl MiniMarketApp {
// // // // //     fn new() -> Self {
// // // // //         Self {
// // // // //             counter: 0,
// // // // //         }
// // // // //     }
// // // // // }

// // // // // impl eframe::App for MiniMarketApp {
// // // // //     fn ui(
// // // // //         &mut self,
// // // // //         ui: &mut egui::Ui,
// // // // //         _frame: &mut eframe::Frame,
// // // // //     ) {
// // // // //         ui.heading("MiniMarket POS");

// // // // //         ui.label("Bienvenue dans votre application de caisse !");

// // // // //         ui.separator();

// // // // //         ui.label(format!("Compteur : {}", self.counter));

// // // // //         if ui.button("+ Ajouter").clicked() {
// // // // //             self.counter += 1;
// // // // //         }

// // // // //         if ui.button("- Retirer").clicked() {
// // // // //             self.counter -= 1;
// // // // //         }
// // // // //     }
// // // // // }

// // // // // fn main() -> eframe::Result<()> {
// // // // //     let options = eframe::NativeOptions::default();

// // // // //     eframe::run_native(
// // // // //         "MiniMarket POS",
// // // // //         options,
// // // // //         Box::new(|_cc| Ok(Box::new(MiniMarketApp::new()))),
// // // // //     )
// // // // // }

// // // // use eframe::egui;

// // // // mod models;
// // // // mod services;

// // // // struct Product {
// // // //     name: String,
// // // //     price: f64,
// // // // }

// // // // struct MiniMarketApp {
// // // //     products: Vec<Product>,
// // // //     product_name: String,
// // // //     product_price: String,
// // // // }

// // // // impl MiniMarketApp {
// // // //     fn new() -> Self {
// // // //         Self {
// // // //             products: Vec::new(),
// // // //             product_name: String::new(),
// // // //             product_price: String::new(),
// // // //         }
// // // //     }
// // // // }

// // // // impl eframe::App for MiniMarketApp {
// // // //     fn ui(
// // // //         &mut self,
// // // //         ui: &mut egui::Ui,
// // // //         _frame: &mut eframe::Frame,
// // // //     ) {
// // // //         ui.heading("MiniMarket POS");
// // // //         ui.label("Gestion des produits");
// // // //         ui.separator();

// // // //         ui.heading("Ajouter un produit");

// // // //         ui.horizontal(|ui| {
// // // //             ui.label("Nom :");

// // // //             ui.text_edit_singleline(&mut self.product_name);
// // // //         });

// // // //         ui.horizontal(|ui| {
// // // //             ui.label("Prix :");

// // // //             ui.text_edit_singleline(&mut self.product_price);
// // // //         });

// // // //         if ui.button("Ajouter le produit").clicked() {
// // // //             let name = self.product_name.trim().to_string();

// // // //             if !name.is_empty() {
// // // //                 if let Ok(price) = self.product_price.trim().parse::<f64>() {
// // // //                     if price >= 0.0 {
// // // //                         self.products.push(Product {
// // // //                             name,
// // // //                             price,
// // // //                         });

// // // //                         self.product_name.clear();
// // // //                         self.product_price.clear();
// // // //                     }
// // // //                 }
// // // //             }
// // // //         }

// // // //         ui.separator();

// // // //         ui.heading("Liste des produits");

// // // //         ui.label(format!(
// // // //             "Nombre de produits : {}",
// // // //             self.products.len()
// // // //         ));

// // // //         for product in &self.products {
// // // //             ui.horizontal(|ui| {
// // // //                 ui.label(&product.name);
// // // //                 ui.label(format!("{:.2} €", product.price));
// // // //             });
// // // //         }
// // // //     }
// // // // }

// // // // fn main() -> eframe::Result<()> {
// // // //     let options = eframe::NativeOptions::default();

// // // //     eframe::run_native(
// // // //         "MiniMarket POS",
// // // //         options,
// // // //         Box::new(|_cc| Ok(Box::new(MiniMarketApp::new()))),
// // // //     )
// // // // }

// // // mod app;
// // // mod config;
// // // mod models;
// // // mod services;

// // // fn main() -> eframe::Result<()> {
// // //     let options = eframe::NativeOptions::default();

// // //     eframe::run_native(
// // //         "MiniMarket POS",
// // //         options,
// // //         Box::new(|_cc| Ok(Box::new(app::MiniMarketApp::new()))),
// // //     )
// // // }

// // mod app;
// // mod config;
// // mod database;
// // mod models;
// // mod services;

// // fn main() -> anyhow::Result<()> {
// //     // 1. Charger les variables du fichier .env
// //     // dotenvy::dotenv().ok();

// //     let env_result = dotenvy::dotenv();

// //     match env_result {
// //         Ok(path) => println!("Fichier .env chargé : {:?}", path),
// //         Err(error) => println!("Erreur de chargement du .env : {}", error),
// //     }

// //     // 2. Lire la configuration
// //     let config = config::AppConfig::from_env()?;

// //     // 3. Créer le runtime Tokio
// //     let runtime = tokio::runtime::Runtime::new()?;

// //     // 4. Créer le pool PostgreSQL
// //     let pool = runtime.block_on(async {
// //         let pool = database::connection::create_pool(&config).await?;

// //         // Vérifier que PostgreSQL répond
// //         sqlx::query("SELECT 1").execute(&pool).await?;

// //         Ok::<_, sqlx::Error>(pool)
// //     })?;

// //     println!("Connexion PostgreSQL réussie !");

// //     // 5. Garder le pool vivant pendant l'application
// //     let _pool = pool;

// //     // 6. Lancer l'interface graphique
// //     let options = eframe::NativeOptions::default();

// //     eframe::run_native(
// //         "MiniMarket POS",
// //         options,
// //         Box::new(|_cc| Ok(Box::new(app::MiniMarketApp::new()))),
// //     )?;

// //     Ok(())
// // }
// mod app;
// mod config;
// mod database;
// mod models;
// mod repositories;
// mod services;

// fn main() -> anyhow::Result<()> {
//     // 1. Charger les variables du fichier .env
//     dotenvy::dotenv().ok();

//     // 2. Charger la configuration
//     let config = config::AppConfig::from_env()?;

//     // 3. Créer le runtime Tokio
//     let runtime = tokio::runtime::Runtime::new()?;

//     // 4. Créer le pool PostgreSQL
//     let pool = runtime.block_on(async { database::connection::create_pool(&config).await })?;

//     println!("Connexion PostgreSQL réussie !");

//     // 5. Exécuter les migrations
//     runtime.block_on(async { database::migrations::run_migrations(&pool).await })?;

//     // 6. Garder le pool vivant pendant l'application
//     let _pool = pool;

//     // 7. Lancer l'interface graphique
//     let options = eframe::NativeOptions::default();

//     eframe::run_native(
//         &config.app_name,
//         options,
//         Box::new(|_cc| Ok(Box::new(app::MiniMarketApp::new()))),
//     )?;

//     Ok(())
// }
mod app;
mod config;
mod database;
mod models;
mod repositories;
mod services;

fn main() -> anyhow::Result<()> {
    // 1. Charger le fichier .env
    dotenvy::dotenv()?;

    // 2. Charger la configuration
    let config = config::AppConfig::from_env()?;

    // 3. Créer le runtime Tokio
    let runtime = tokio::runtime::Runtime::new()?;

    // 4. Créer le pool PostgreSQL
    let pool = runtime.block_on(async { database::connection::create_pool(&config).await })?;

    println!("Connexion PostgreSQL réussie !");

    // 5. Exécuter les migrations
    runtime.block_on(async { database::migrations::run_migrations(&pool).await })?;

    // 6. Construire l'application avec les données PostgreSQL
    let app = app::MiniMarketApp::new(pool.clone(), runtime.handle().clone())?;

    // 7. Lancer l'interface graphique
    let options = eframe::NativeOptions::default();

    eframe::run_native(
        &config.app_name,
        options,
        Box::new(move |_cc| Ok(Box::new(app))),
    )?;

    Ok(())
}
