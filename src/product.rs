use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]

pub struct Product {
    pub id: u32,
    pub name: String,
    pub quantity: u32,
    pub price: f64,
}

impl Product {
    pub fn new(id: u32, name: String, price: f64, quantity: u32) -> Product {
        Product {
            id,
            name,
            quantity,
            price,
        }
    }

    pub fn total_value(&self) -> f64 {
        let total_price: f64 = self.quantity as f64 * self.price;
        total_price
    }
    pub fn is_available(&self) -> bool {
        self.quantity > 0
    }
}

