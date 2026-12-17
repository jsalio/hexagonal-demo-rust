# Agenda web

Interfaz en React (Vite + TypeScript) que consume la API REST de `mini_agend`. Un directorio
telefónico: contactos agrupados por inicial, nombre y teléfono unidos por puntos guía, búsqueda
contra la API, y un panel lateral para crear y editar.

## Cómo ejecutarla

```bash
# Terminal 1: la API (desde la raíz del repo)
cargo run --features api

# Terminal 2: la interfaz
cd web
npm install
npm run dev        # http://localhost:5173
```

El servidor de desarrollo reenvía `/contacts` a la API, así que el navegador solo habla con un
origen y no hace falta CORS. Para saber a qué puerto reenviar lee `API_PORT` del `.env` de la
raíz del repo (3000 si no está definido). Una variable exportada en la shell gana sobre el archivo,
y `API_URL` sustituye la dirección completa:

```bash
API_URL=http://127.0.0.1:4300 npm run dev
```

## Scripts

| Comando | Qué hace |
|---|---|
| `npm run dev` | Servidor de desarrollo con recarga |
| `npm run build` | Comprueba los tipos y genera `dist/` |
| `npm test` | Tests con Vitest y Testing Library (la API se simula con un `fetch` falso) |

## Estructura

```text
src/
├── api.ts            # Llamadas a la API y traducción de sus mensajes de error
├── directory.ts      # Orden y agrupación por inicial
├── App.tsx           # Estado: búsqueda, carga, panel abierto, confirmación de borrado
├── ContactList.tsx   # El listado con solapas
├── ContactSheet.tsx  # Panel para crear y editar
├── styles.css        # Todo el diseño
└── *.test.ts(x)
```

## Límites conocidos

* Solo hay proxy de desarrollo. La API no sirve archivos estáticos ni activa CORS, así que para
  publicar `dist/` hace falta un servidor que lo sirva y reenvíe `/contacts` a la API.
* Un nombre que contenga `/` no se puede editar ni borrar: la API lo recibe en la ruta.
* La API no tiene autenticación.
