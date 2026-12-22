# Hexagonal Demo Rust (`mini_agend`)

Aplicación de agenda de contactos en Rust diseñada con **Arquitectura Hexagonal (Ports & Adapters)**, **Casos de Uso** desacoplados y soporte para múltiples adaptadores tanto de **persistencia** (`SQLite`, `JSON`) como de **presentación** (`TUI` con Ratatui, `CLI` clásica y una **API REST** con Axum). Una **interfaz web en React** (`web/`) consume esa API.

---

## Arquitectura

```text
src/
├── main.rs                      # Composition root: crea el almacén (`create_store`) y arranca la presentación
│
├── domain/                      # Núcleo de negocio (sin dependencias de IO ni frameworks)
│   ├── contact.rs               # Entidad Contact
│   └── error.rs                 # AgendaError y StorageError
│
├── application/                 # Capa de aplicación
│   ├── ports/
│   │   ├── repository_base.rs   # ReadOperations / WriteOperations / RepositoryBase<Entity> (genérico)
│   │   └── contact_base.rs      # ContactRepositoryStore: el contrato que reciben casos de uso y presentaciones
│   └── use_cases/contact/       # Casos de uso: create, edit, list, remove, search
│
├── infrastructure/              # Adaptadores secundarios (implementación de puertos)
│   └── storage/
│       ├── db/contact_store.rs  # SqliteContactStore (rusqlite bundled)
│       └── json_contact_store.rs # JsonContactStore (serde_json, escritura atómica)
│
├── presentation/                # Adaptadores primarios (interfaces de usuario)
│   ├── mod.rs                   # Selector de presentación (CLI / TUI / API)
│   ├── cli/                     # Menú interactivo clásico por consola
│   ├── tui/                     # TUI con Ratatui (patrón Model–View–Update)
│   └── api/                     # API REST con Axum (feature `api`)
│       ├── mod.rs               # Router (`router`) y arranque del servidor (`run`)
│       ├── handler.rs           # Un handler por endpoint + fallbacks 404/405
│       ├── dto.rs               # Cuerpos de entrada, query y respuestas (con esquemas OpenAPI)
│       ├── openapi.rs           # `ApiDoc`: documento OpenAPI generado en compilación (utoipa)
│       ├── api_json.rs          # Extractor `ApiJson`: lee, valida (zod-rs) y rechaza en JSON
│       └── api_error.rs         # `ApiError`: traduce `AgendaError` a estado HTTP + JSON
│
└── unit_test/                   # Tests unitarios por capa (helpers, storage, use_cases, presentation)
```

* **`domain/`** y **`application/`** no conocen detalles de SQLite, JSON, terminal ni frameworks UI.
* Las presentaciones dependen del contrato `ContactRepositoryStore` y de los casos de uso. La CLI y la TUI reciben `&mut dyn ContactRepositoryStore`; la API recibe el almacén **por valor** (`Box<dyn ContactRepositoryStore + Send>`), porque el servidor debe ser su dueño mientras corre: se comparte entre peticiones como `Arc<Mutex<…>>`.
* **No hay copia en memoria de los contactos.** Cada operación (listar, buscar, crear, editar, borrar) va al almacenamiento, así que varios procesos sobre el mismo archivo ven los cambios de los demás. Antes, un `Agenda` cargaba la lista una vez y la guardaba entera en cada cambio, y el último en escribir pisaba al resto.
* El contrato es genérico y se compone de lecturas (`one`, `filter`, `all`, `exists`, `count`) y escrituras (`save`, `update`, `delete_one`). Los predicados son `&dyn Fn(&Entity) -> bool` y no `impl Fn`: un método genérico no cabe en una vtable y el trait dejaría de poder usarse como `dyn`. `ContactRepositoryStore` fija la entidad (`Contact`) y el error (`AgendaError`); cualquier tipo que cumpla `RepositoryBase<Contact, Error = AgendaError>` lo satisface sin más código (*blanket impl*).
* Un contacto se identifica por su **nombre** (único por regla de negocio), no por `id`: las filas que se leen no traen el `id` de la base de datos.
* `web/` es un proyecto aparte (Vite + React + TypeScript) que solo habla con la API por HTTP: no comparte código con el crate de Rust. Ver [`web/README.md`](web/README.md).
* La TUI (`tui`, activada por defecto) y la API (`api`, desactivada por defecto) son Cargo features opcionales para poder compilar otras presentaciones sin arrastrar dependencias innecesarias.

---

## Requisitos

* Toolchain de Rust compatible con **edition 2024**.
* `rusqlite` incluye la feature `bundled`, por lo que no necesitas tener `sqlite3` instalado en el sistema.
* Solo para la interfaz web (`web/`): Node.js y npm (probado con Node 22).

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

### API REST (feature `api`)

La API es opcional: hay que compilar con `--features api`.

```bash
cargo run --features api -- --api
# o usando variable de entorno:
UI=api cargo run --features api
```

Escucha en `127.0.0.1` y en el puerto de `API_PORT` (por defecto `3000`). Usa el mismo almacenamiento que el resto de presentaciones (`STORAGE`). Se detiene con `Ctrl+C`.

| Método y ruta | Efecto | Éxito | Errores |
|---|---|---|---|
| `GET /contacts` | Lista todos los contactos | `200` + lista | — |
| `GET /contacts?q=ana` | Busca por nombre (sin distinguir mayúsculas) | `200` + lista | — |
| `POST /contacts` | Crea un contacto | `201` + contacto | `409`, `422` |
| `PUT /contacts/{name}` | Reemplaza teléfono y correo (el nombre no cambia) | `200` + contacto | `404`, `422` |
| `DELETE /contacts/{name}` | Elimina el contacto | `204` sin cuerpo | `404` |

Cuerpos de entrada (JSON):

```jsonc
// POST /contacts
{ "name": "Ana", "phone_number": "111", "email": "ana@mail.com" }
// PUT /contacts/Ana  (el nombre viaja en la ruta)
{ "phone_number": "222", "email": "nuevo@mail.com" }
```

Todos los errores responden `{"error": "<mensaje>"}` con `content-type: application/json`:

| Código | Cuándo |
|---|---|
| `404` | El contacto no existe, o la ruta no existe |
| `405` | Método no permitido en una ruta existente (incluye la cabecera `Allow`) |
| `409` | El contacto ya existe |
| `415` | El cuerpo no se envía con `content-type: application/json` |
| `400` | JSON mal formado |
| `422` | Campo en blanco, ausente o de tipo incorrecto (ver [Validación de entrada](#validación-de-entrada)), o intento de cambiar el nombre |
| `500` | Fallo de almacenamiento: el cliente recibe un mensaje genérico y el detalle se escribe en `stderr` del servidor |

### Validación de entrada

Los cuerpos de `POST` y `PUT` se validan **antes** de llegar al caso de uso, con [`zod-rs`](https://crates.io/crates/zod-rs) (dependencia opcional de la feature `api`). Las reglas se declaran en `dto.rs` con `#[zod(...)]`:

| Campo | Regla |
|---|---|
| `name` (solo `POST`), `phone_number`, `email` | Debe contener al menos un carácter que no sea espacio en blanco (`regex(r"\S")`); si falla, el mensaje es `<campo>: must not be blank` |

* Se reportan **todos** los campos que fallan en una sola respuesta, separados por `; `, por ejemplo `{"error": "name: must not be blank; email: Value is required but was not provided"}`. El orden de los campos no está garantizado. El mensaje de la regla "en blanco" se traduce a `must not be blank`; los demás (`Value is required...`, `Invalid input: expected string, received number`) son los de `zod-rs`.
* Un campo ausente o de tipo incorrecto (`"name": 5`) también responde `422`. Los campos que sobran se ignoran.
* El JSON mal formado (`400`) y el `content-type` incorrecto (`415`) se rechazan antes, al leer el cuerpo.
* Estas reglas son un filtro temprano: **no son más estrictas que las del caso de uso**, que sigue siendo la autoridad final (CLI, TUI y API comparten sus reglas de negocio). Por eso no se valida el formato del correo ni longitudes máximas: el caso de uso no las exige, y exigirlas solo en la API haría que la API rechazara datos que la CLI y la TUI aceptan. Si se quieren, primero hay que endurecer el caso de uso.
* Se usa `zod-rs` sin su feature `axum`, porque esa integración depende de `axum 0.7` y este proyecto usa `0.8`.

```bash
curl -i -X POST -H 'content-type: application/json' \
  -d '{"name":"Ana","phone_number":"111","email":"ana@mail.com"}' \
  http://localhost:3000/contacts
```

La ruta `GET /` devuelve `Hello, World!`; es solo una comprobación de que el servidor está vivo.

### Documentación interactiva (Swagger UI)

Con el servidor en marcha:

| URL | Qué es |
|---|---|
| `http://localhost:3000/swagger-ui` | Swagger UI: explorar y probar los endpoints desde el navegador |
| `http://localhost:3000/api-docs/openapi.json` | El documento OpenAPI 3.1 en JSON |

El documento se genera en compilación con `utoipa` a partir de las anotaciones `#[utoipa::path]` de `handler.rs` y de los tipos con `ToSchema` de `dto.rs`; `utoipa-swagger-ui` lo sirve (con la feature `vendored`, la interfaz va incluida y no se descarga nada al compilar). Al añadir o cambiar un endpoint hay que actualizar su anotación y registrarlo en `paths(...)` de `openapi.rs`; un test comprueba que los 4 endpoints actuales y sus códigos de respuesta figuran en el documento.

### Interfaz web (React)

Hay una interfaz en React que consume la API, en [`web/`](web/README.md):

```bash
cargo run --features api      # la API
cd web && npm install && npm run dev   # http://localhost:5173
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

Si el almacenamiento no se puede abrir, el programa imprime el error y termina; no hay valor por defecto silencioso.

**Varios procesos a la vez.** La CLI, la TUI y la API pueden usar el mismo `agenda.db` al mismo tiempo y ven los cambios de las demás, porque ninguna guarda una copia. La CLI y la API consultan en cada acción o petición; la TUI recarga la tabla cada 2 segundos (conservando el contacto seleccionado y el filtro de búsqueda) y no lo hace mientras hay un formulario o una confirmación abiertos. Límites actuales:

* SQLite decide los nombres repetidos con un índice único (`save` devuelve `AlreadyExists`), usa modo WAL y espera hasta 10 s a que otro proceso suelte su bloqueo. Si una `agenda.db` antigua ya tiene nombres repetidos, el programa no arranca y lo explica: hay que resolverlos a mano, no se borra nada.
* `JsonContactStore` rechaza nombres repetidos en `save`, pero reescribe el archivo entero en cada cambio y no usa bloqueo: dos escrituras en el mismo instante pueden pisarse o pasar las dos la comprobación (la escritura es atómica, así que el archivo nunca queda a medias).
* SQLite y JSON usan el mismo nombre de archivo (`agenda.db`); no cambies de uno a otro sin borrarlo o moverlo.

### Variables de entorno (`env.sample`)

El archivo `env.sample` lista las variables soportadas y los únicos valores que el código reconoce:

| Variable  | Valor reconocido | Efecto                                                                 |
|-----------|------------------|------------------------------------------------------------------------|
| `STORAGE` | `json`           | Usa JSON; cualquier otro valor o ausencia usa SQLite (ambos en `agenda.db`). |
| `UI`      | `cli`            | Usa la CLI; cualquier otro valor o ausencia usa la TUI. Se ignora sin la feature `tui`. `--cli` tiene prioridad. |
| `UI`      | `api`            | Arranca la API REST. Solo existe con la feature `api`; sin ella se ignora. Equivale al argumento `--api`. `--cli` tiene prioridad. |
| `API_PORT` | número `1`–`65535` | Puerto de la API (solo con `UI=api` / `--api`). Por defecto `3000`; vacío equivale a no definirlo. Un valor inválido detiene el servidor con un error. La interfaz web de desarrollo (`web/`) lee este mismo valor del `.env` para saber a dónde reenviar. |

La app carga `.env` al arrancar (lo busca en el directorio actual y en sus padres), así que basta con:

```bash
cp env.sample .env
# edita .env y ejecuta normalmente
cargo run
```

* Una variable ya definida en el entorno real **gana** sobre la del archivo.
* Formato: una línea `CLAVE=valor` por variable (se admiten espacios alrededor de `=` y comillas en el valor). Los comentarios empiezan con `#`, en su propia línea o tras el valor; cualquier otro texto tras el valor (por ejemplo `///`) es un error de lectura. Si una línea no se puede interpretar, la carga se detiene ahí: las variables anteriores sí quedan cargadas, las posteriores no, y se escribe una advertencia en `stderr`.
* Los argumentos `--cli` y `--api` tienen prioridad sobre `UI`.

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
# Ejecutar toda la suite (incluye tests de TUI, casos de uso y almacenamiento)
cargo test

# Ejecutar tests compilando solo la CLI (sin ratatui/crossterm)
cargo test --no-default-features

# Incluir los tests de los endpoints de la API (usan tower::oneshot, sin abrir puertos)
cargo test --features api

# Generar documentación Rustdoc
cargo doc --no-deps

# Tests de la interfaz web (no necesitan la API en marcha)
cd web && npm test
```

