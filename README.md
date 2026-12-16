# Hexagonal Demo Rust (`mini_agend`)

Aplicación de agenda de contactos en Rust diseñada con **Arquitectura Hexagonal (Ports & Adapters)**, **Casos de Uso** desacoplados y soporte para múltiples adaptadores tanto de **persistencia** (`SQLite`, `JSON`, memoria) como de **presentación** (`TUI` con Ratatui y `CLI` clásica).

---

## Arquitectura

```text
src/
├── main.rs                      # Composition root: configura storage, repositorio y presentación
│
├── domain/                      # Núcleo de negocio (sin dependencias de IO ni frameworks)
│   ├── contact.rs               # Entidad Contact
│   └── error.rs                 # AgendaError y StorageError
│
├── application/                 # Capa de aplicación
│   ├── ports/
│   │   ├── agenda_repository.rs # Puerto AgendaRespository (contrato del repositorio)
│   │   └── storage.rs           # Puerto IStorage (contrato de persistencia)
│   └── use_cases/contact/       # Casos de uso: create, edit, list, remove, search
│
├── infrastructure/              # Adaptadores secundarios (implementación de puertos)
│   ├── repository/agenda.rs     # Agenda (implementa AgendaRespository sobre IStorage)
│   └── storage/
│       ├── sqlite_storage.rs    # Persistencia en SQLite (rusqlite bundled)
│       ├── json_storage.rs      # Persistencia atómica en JSON (serde / serde_json)
│       └── memory_storage.rs    # Persistencia en memoria
│
├── presentation/                # Adaptadores primarios (interfaces de usuario)
│   ├── mod.rs                   # Selector de presentación (CLI / TUI)
│   ├── cli/                     # Menú interactivo clásico por consola
│   └── tui/                     # TUI con Ratatui (patrón Model–View–Update)
│
└── unit_test/                   # Tests unitarios por capa (helpers, repository, storage, use_cases, presentation)
```

* **`domain/`** y **`application/`** no conocen detalles de SQLite, JSON, terminal ni frameworks UI.
* Las presentaciones dependen únicamente del puerto `AgendaRespository` y de los casos de uso.
* La TUI es una Cargo feature opcional (`tui`, activada por defecto) para poder compilar otras presentaciones sin arrastrar dependencias innecesarias.

---

## Requisitos

* Toolchain de Rust compatible con **edition 2024**.
* `rusqlite` incluye la feature `bundled`, por lo que no necesitas tener `sqlite3` instalado en el sistema.

---

## Cómo ejecutar

### Presentación TUI (por defecto)

```bash
cargo run
```

### Presentación CLI clásica

```bash
cargo run -- --cli
# o usando variable de entorno:
UI=cli cargo run
```

### Compilar / ejecutar sin la feature `tui`

```bash
cargo run --no-default-features
```

### Elegir motor de almacenamiento (`STORAGE`)

Por defecto usa **SQLite** en `agenda.db`. Puedes cambiar a **JSON** con:

```bash
STORAGE=json cargo run
```

### Variables de entorno (`env.sample`)

El archivo `env.sample` lista las variables soportadas y los únicos valores que el código reconoce:

| Variable  | Valor reconocido | Efecto                                                                 |
|-----------|------------------|------------------------------------------------------------------------|
| `STORAGE` | `json`           | Usa JSON; cualquier otro valor o ausencia usa SQLite (ambos en `agenda.db`). |
| `UI`      | `cli`            | Usa la CLI; cualquier otro valor o ausencia usa la TUI. Se ignora sin la feature `tui`. `--cli` tiene prioridad. |

Para usarlo:

```bash
cp env.sample .env
# edita .env y luego expórtalo en tu shell (la app no carga .env por sí sola):
set -a; source .env; set +a
cargo run
```

`.env` está en `.gitignore`; solo `env.sample` se versiona.

---

## Atajos en la TUI (`ratatui`)

| Tecla | Acción |
| --- | --- |
| `↑` / `↓` o `j` / `k` | Mover selección en la tabla |
| `a` | Abrir formulario para crear contacto |
| `e` | Editar teléfono y correo del contacto seleccionado |
| `d` / `Delete` | Eliminar contacto seleccionado (con confirmación) |
| `/` | Búsqueda en vivo (`Enter` mantiene filtro, `Esc` limpia) |
| `Tab` / `Shift+Tab` | Cambiar de campo dentro del formulario |
| `Enter` | Guardar formulario / confirmar acción |
| `Esc` | Cancelar modal o salir |
| `q` / `Ctrl+C` | Salir de la aplicación |

---

## Tests y documentación

```bash
# Ejecutar toda la suite (incluye tests de TUI, casos de uso, repositorio y storage)
cargo test

# Ejecutar tests compilando solo la CLI (sin ratatui/crossterm)
cargo test --no-default-features

# Generar documentación Rustdoc
cargo doc --no-deps
```

