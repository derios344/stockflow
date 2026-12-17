mod inventory;
mod product;

use clap::{CommandFactory, Parser, Subcommand};
use inventory::Inventory;
use product::Product;
use serde::Deserialize;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Debug, Parser)]
#[command(
    name = "stockflow",
    version,
    about = "Administra inventario desde la terminal"
)]
struct Cli {
    #[arg(short, long, global = true, default_value = "products.json")]
    file: PathBuf,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    #[command(about = "Lista todos los productos")]
    List,
    #[command(about = "Agrega un producto al inventario")]
    Add {
        #[arg(long)]
        id: u32,
        #[arg(long)]
        name: String,
        #[arg(long, value_parser = parse_price)]
        price: f64,
        #[arg(long)]
        quantity: u32,
    },
    #[command(about = "Muestra los detalles de un producto")]
    Show { id: u32 },
    #[command(about = "Actualiza uno o más campos de un producto")]
    Update {
        id: u32,
        #[arg(long)]
        name: Option<String>,
        #[arg(long, value_parser = parse_price)]
        price: Option<f64>,
        #[arg(long)]
        quantity: Option<u32>,
    },
    #[command(about = "Elimina un producto")]
    Remove { id: u32 },
    #[command(about = "Muestra el valor total y las unidades del inventario")]
    Summary,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum ProductFile {
    Multiple(Vec<Product>),
    Single(Product),
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), Box<dyn Error>> {
    let Some(command) = cli.command else {
        Cli::command().print_help()?;
        println!();
        return Ok(());
    };
    let mut inventory = load_inventory(&cli.file)?;

    match command {
        Commands::List => list_products(&inventory),
        Commands::Add {
            id,
            name,
            price,
            quantity,
        } => {
            validate_name(&name)?;
            if inventory.find_product_by_id(id).is_some() {
                return Err(input_error(format!("ya existe un producto con ID {id}")).into());
            }

            inventory.add_product(Product::new(id, name, price, quantity));
            save_inventory(&cli.file, &inventory)?;
            println!("Producto {id} agregado.");
        }
        Commands::Show { id } => {
            let product = inventory
                .find_product_by_id(id)
                .ok_or_else(|| input_error(format!("no existe un producto con ID {id}")))?;
            print_product(product);
        }
        Commands::Update {
            id,
            name,
            price,
            quantity,
        } => {
            if name.is_none() && price.is_none() && quantity.is_none() {
                return Err(input_error("indica al menos un campo para actualizar").into());
            }
            if let Some(name) = &name {
                validate_name(name)?;
            }

            let product = inventory
                .find_product_by_id_mut(id)
                .ok_or_else(|| input_error(format!("no existe un producto con ID {id}")))?;
            if let Some(name) = name {
                product.name = name;
            }
            if let Some(price) = price {
                product.price = price;
            }
            if let Some(quantity) = quantity {
                product.quantity = quantity;
            }
            save_inventory(&cli.file, &inventory)?;
            println!("Producto {id} actualizado.");
        }
        Commands::Remove { id } => {
            if inventory.remove_product(id).is_none() {
                return Err(input_error(format!("no existe un producto con ID {id}")).into());
            }
            save_inventory(&cli.file, &inventory)?;
            println!("Producto {id} eliminado.");
        }
        Commands::Summary => {
            let units: u64 = inventory
                .products()
                .iter()
                .map(|product| u64::from(product.quantity))
                .sum();
            let value: f64 = inventory.products().iter().map(Product::total_value).sum();
            println!("Productos: {}", inventory.count_products());
            println!("Unidades: {units}");
            println!("Valor total: ${value:.2}");
        }
    }

    Ok(())
}

fn load_inventory(path: &Path) -> Result<Inventory, Box<dyn Error>> {
    if !path.exists() {
        return Ok(Inventory::new());
    }

    let contents = std::fs::read_to_string(path)?;
    let parsed: ProductFile = serde_json::from_str(&contents)?;
    let products = match parsed {
        ProductFile::Multiple(products) => products,
        ProductFile::Single(product) => vec![product],
    };

    let mut inventory = Inventory::new();
    for product in products {
        if inventory.find_product_by_id(product.id).is_some() {
            return Err(input_error(format!(
                "el archivo contiene IDs duplicados: {}",
                product.id
            ))
            .into());
        }
        inventory.add_product(product);
    }
    Ok(inventory)
}

fn save_inventory(path: &Path, inventory: &Inventory) -> Result<(), Box<dyn Error>> {
    let json = serde_json::to_string_pretty(inventory.products())?;
    std::fs::write(path, format!("{json}\n"))?;
    Ok(())
}

fn list_products(inventory: &Inventory) {
    if inventory.products().is_empty() {
        println!("El inventario está vacío.");
        return;
    }

    println!(
        "{:<6} {:<24} {:>10} {:>10} {:>12}",
        "ID", "NOMBRE", "CANTIDAD", "PRECIO", "VALOR"
    );
    for product in inventory.products() {
        println!(
            "{:<6} {:<24} {:>10} {:>10.2} {:>12.2}",
            product.id,
            product.name,
            product.quantity,
            product.price,
            product.total_value()
        );
    }
}

fn print_product(product: &Product) {
    println!("ID: {}", product.id);
    println!("Nombre: {}", product.name);
    println!("Precio: ${:.2}", product.price);
    println!("Cantidad: {}", product.quantity);
    println!("Valor total: ${:.2}", product.total_value());
    println!(
        "Disponible: {}",
        if product.is_available() { "sí" } else { "no" }
    );
}

fn validate_name(name: &str) -> Result<(), Box<dyn Error>> {
    if name.trim().is_empty() {
        return Err(input_error("el nombre no puede estar vacío").into());
    }
    Ok(())
}

fn parse_price(value: &str) -> Result<f64, String> {
    let price: f64 = value
        .parse()
        .map_err(|_| "el precio debe ser un número válido".to_string())?;
    if !price.is_finite() || price < 0.0 {
        return Err("el precio debe ser un número finito mayor o igual a cero".to_string());
    }
    Ok(price)
}

fn input_error(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidInput, message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loads_existing_single_product_json() {
        let path = std::env::temp_dir().join(format!(
            "stockflow-single-product-{}.json",
            std::process::id()
        ));
        std::fs::write(
            &path,
            r#"{"id":1,"name":"Producto 1","quantity":5,"price":10.0}"#,
        )
        .unwrap();

        let inventory = load_inventory(&path).unwrap();

        assert_eq!(inventory.count_products(), 1);
        assert_eq!(inventory.find_product_by_id(1).unwrap().total_value(), 50.0);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn price_parser_rejects_negative_and_non_finite_values() {
        assert!(parse_price("-1").is_err());
        assert!(parse_price("NaN").is_err());
        assert_eq!(parse_price("12.50").unwrap(), 12.5);
    }
}
