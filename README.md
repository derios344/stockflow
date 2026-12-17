# StockFlow

CLI de inventario liviana, escrita en Rust. Los cambios se guardan en `products.json` en el directorio actual; usa `--file` para elegir otro archivo.

## Requisitos

- Rust y Cargo

## Uso

```text
cargo install --path .
stockflow --help
cargo run -- --help
cargo run -- --file inventario.json list
cargo run -- add --id 1 --name "Teclado mecánico" --price 75.50 --quantity 12
cargo run -- show 1
cargo run -- update 1 --price 69.99 --quantity 8
cargo run -- remove 1
cargo run -- summary
```

<<<<<<< HEAD
Al usar `cargo run`, el separador `--` es necesario: todo lo que aparece después se pasa a StockFlow, no a Cargo. Por ejemplo, `cargo run -- --file inventario.json list`. Cargo está configurado para ocultar sus mensajes de compilación/ejecución por defecto; la salida de StockFlow sigue visible. Sin argumentos, StockFlow muestra la ayuda.
=======
- [x] Product data structure
- [x] Inventory value calculation
- [x] Product availability checking
- [x] Inventory management
- [x] JSON data persistence
- [ ] Command-line interface
>>>>>>> 5840ca7443be852cc0879a65816aaf1a3d1f3324

También se puede compilar e invocar el ejecutable `stockflow` directamente. `--file` puede usarse antes o después del subcomando.

<<<<<<< HEAD
## Comandos
=======
- Rust
- Cargo
- Serde
- Clap (planned)
>>>>>>> 5840ca7443be852cc0879a65816aaf1a3d1f3324

- `list`: lista productos y el valor de cada stock.
- `add`: crea un producto; los IDs deben ser únicos.
- `show <ID>`: muestra el detalle y disponibilidad de un producto.
- `update <ID>`: actualiza uno o más campos con `--name`, `--price` o `--quantity`.
- `remove <ID>`: elimina el producto.
- `summary`: muestra cantidad de productos, unidades y valor total.

El precio debe ser un número finito mayor o igual a cero y el nombre no puede estar vacío. Los archivos nuevos se guardan como un arreglo JSON; también se puede leer el formato anterior que contenía un único producto.
