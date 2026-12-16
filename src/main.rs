mod product;
mod inventory;
    
use product::Product;
use inventory::Inventory;

fn main() {
    let mut inventory = Inventory::new();
    inventory.add_product(Product::new(1, "Product 1".to_string(), 10.0, 5));
    inventory.add_product(Product::new(2, "Product 2".to_string(), 20.0, 5));  
    inventory.add_product(Product::new(3, "Product 3".to_string(), 30.0, 5));

    println!("Total products in inventory: {}", inventory.count_products());
    inventory.remove_product(2);
    println!("Total products in inventory after removal: {}", inventory.count_products());
    inventory.show_products();
}
