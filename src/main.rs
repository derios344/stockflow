mod product;

use product::Product;

fn main() {
    let product = Product::new(1, "Producto 1".to_string(), 10.0, 5);

    let json = match serde_json::to_string_pretty(&product) {
        Ok(json) => json,
        Err(error) => {
            eprintln!("No se pudo convertir el producto a JSON: {}", error);
            return;
        }
    };

    match std::fs::write("products.json", json) {
        Ok(()) => println!("Archivo products.json creado correctamente."),
        Err(error) => eprintln!("No se pudo guardar products.json: {}", error),
    }
}