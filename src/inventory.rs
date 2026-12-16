use crate::product::Product;

pub struct Inventory{
    products: Vec<Product>
}

impl Inventory{
    pub fn new() -> Inventory{
        Inventory{
            products: Vec::new()
        }
    }

    pub fn add_product(&mut self, product: Product){
        self.products.push(product);
    }

    pub fn count_products(&self) -> usize{
        self.products.len()
    }

    pub fn find_product_by_id(&self, id: u32) -> Option<&Product>{
        self.products.iter().find(|product| product.id == id)
    }

    pub fn remove_product(&mut self, id: u32) {
        self.products.retain(|product| product.id != id);
    }

    pub fn show_products(&self) {
        for product in &self.products {
            println!("Product ID: {}, Name: {}, Quantity: {}, Price: {}, Total Value: {}, Available: {}", 
                product.id, 
                product.name, 
                product.quantity, 
                product.price, 
                product.total_value(), 
                product.is_available()
            );
        }
    }
}