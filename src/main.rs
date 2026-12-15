mod product;

use product::Product;

fn main() {
    let product1 = Product{
        id: 1,
        name: String::from("Teclado"),
        quantity: 15,
        price: 25000.0,
    };
    println!("{:?}", product1);
    println!("Valor del inventario {}", product1.total_value())
}
