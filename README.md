# StockFlow

<p align="center">
  <strong>Gestiona tu inventario desde la terminal.</strong><br>
  CLI liviana escrita en Rust, con persistencia local en JSON.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/Rust-CLI-orange?logo=rust&logoColor=white" alt="Rust CLI">
  <img src="https://img.shields.io/badge/plataforma-Windows%20%7C%20Linux%20%7C%20macOS-blue" alt="Plataformas compatibles">
</p>

---

## Características

- Agrega, consulta, actualiza y elimina productos.
- Calcula automáticamente el valor de cada producto y del inventario.
- Guarda los datos en JSON.
- Permite elegir el archivo de persistencia.
- Valida nombres, precios e IDs duplicados.
- Compatible con el formato anterior de un solo producto.

## Tecnologías

- [Rust](https://www.rust-lang.org/) y Cargo
- [Clap](https://docs.rs/clap/) para la interfaz de línea de comandos
- [Serde](https://serde.rs/) y Serde JSON para la persistencia

## Requisitos

- Rust y Cargo instalados
- Terminal compatible con tu sistema operativo

## Instalación

Desde la raiz del proyecto:

```bash
cargo install --path .
```

El ejecutable quedará disponible como `stockflow`.

## Inicio rapido

```bash
# Agregar un producto
stockflow add --id 1 --name "Teclado mecánico" --price 75.50 --quantity 12

# Listar el inventario
stockflow list

# Consultar un producto
stockflow show 1

# Actualizar campos
stockflow update 1 --price 69.99 --quantity 8

# Ver el resumen
stockflow summary

# Eliminar un producto
stockflow remove 1
```

También puedes ejecutar el proyecto directamente con Cargo:

```bash
cargo run -- add --id 1 --name "Teclado mecánico" --price 75.50 --quantity 12
cargo run -- list
```

> Al usar `cargo run`, el `--` separa los argumentos de Cargo y los argumentos de StockFlow.

## Comandos

| Comando | Descripcion |
| --- | --- |
| `list` | Lista todos los productos y el valor de su stock. |
| `add --id <ID> --name <NOMBRE> --price <PRECIO> --quantity <CANTIDAD>` | Agrega un producto nuevo. |
| `show <ID>` | Muestra los datos y disponibilidad de un producto. |
| `update <ID> [--name <NOMBRE>] [--price <PRECIO>] [--quantity <CANTIDAD>]` | Actualiza uno o más campos. |
| `remove <ID>` | Elimina un producto por su ID. |
| `summary` | Muestra la cantidad de productos, unidades y valor total. |

Puedes ver la ayuda completa ejecutando:

```bash
stockflow --help
stockflow <comando> --help
```

## Archivo de datos

Por defecto, StockFlow lee y guarda `products.json` en el directorio actual.

Para usar otro archivo:

```bash
stockflow --file inventario.json list
stockflow list --file inventario.json
```

El archivo se guarda como un arreglo JSON:

```json
[
  {
    "id": 1,
    "name": "Teclado mecánico",
    "quantity": 12,
    "price": 75.5
  }
]
```

## Reglas de datos

- Los IDs deben ser únicos.
- El nombre no puede estar vacio.
- El precio debe ser un número finito mayor o igual que cero.
- La cantidad debe ser un número entero sin signo.

## Desarrollo

```bash
# Compilar
cargo build

# Ejecutar pruebas
cargo test

# Ejecutar la ayuda
cargo run -- --help
```
