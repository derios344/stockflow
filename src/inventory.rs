use crate::product::Product;

pub struct Inventory {
    products: Vec<Product>,
}

impl Inventory {
    pub fn new() -> Inventory {
        Inventory {
            products: Vec::new(),
        }
    }

    pub fn add_product(&mut self, product: Product) {
        self.products.push(product);
    }

    pub fn products(&self) -> &[Product] {
        &self.products
    }

    pub fn count_products(&self) -> usize {
        self.products.len()
    }

    pub fn find_product_by_id(&self, id: u32) -> Option<&Product> {
        self.products.iter().find(|product| product.id == id)
    }

    pub fn find_product_by_id_mut(&mut self, id: u32) -> Option<&mut Product> {
        self.products.iter_mut().find(|product| product.id == id)
    }

    pub fn remove_product(&mut self, id: u32) -> Option<Product> {
        let index = self.products.iter().position(|product| product.id == id)?;
        Some(self.products.remove(index))
    }
}
