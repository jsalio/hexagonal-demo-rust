import { useCallback, useEffect, useRef, useState } from 'react'
import { ApiError, listContacts, removeContact } from './api'
import { ContactList } from './ContactList'
import { ContactSheet, type SheetMode } from './ContactSheet'
import type { Contact } from './types'

type Notice = { kind: 'ok' | 'error'; text: string }

const SEARCH_DELAY_MS = 250

export function App() {
  const [query, setQuery] = useState('')
  const [search, setSearch] = useState('')
  const [contacts, setContacts] = useState<Contact[]>([])
  const [loading, setLoading] = useState(true)
  const [unreachable, setUnreachable] = useState(false)
  const [reloads, setReloads] = useState(0)
  const [sheet, setSheet] = useState<SheetMode | null>(null)
  const [confirming, setConfirming] = useState<string | null>(null)
  const [deleting, setDeleting] = useState(false)
  const [notice, setNotice] = useState<Notice | null>(null)
  const opener = useRef<HTMLElement | null>(null)

  // Typing in the box waits a moment before it becomes a request.
  useEffect(() => {
    const timer = setTimeout(() => setSearch(query), SEARCH_DELAY_MS)
    return () => clearTimeout(timer)
  }, [query])

  useEffect(() => {
    const controller = new AbortController()
    setLoading(true)
    listContacts(search, controller.signal)
      .then((found) => {
        setContacts(found)
        setUnreachable(false)
        setLoading(false)
      })
      .catch((error) => {
        if (controller.signal.aborted) return
        if (!(error instanceof ApiError)) throw error
        setUnreachable(true)
        setLoading(false)
      })
    return () => controller.abort()
  }, [search, reloads])

  useEffect(() => {
    if (!notice) return
    const timer = setTimeout(() => setNotice(null), 5000)
    return () => clearTimeout(timer)
  }, [notice])

  const reload = useCallback(() => setReloads((count) => count + 1), [])

  // The page behind the panel becomes `inert` as soon as the panel opens, which drops focus to
  // the document. Remember what had it, and hand it back once the panel is gone.
  const openSheet = useCallback((mode: SheetMode) => {
    opener.current = document.activeElement as HTMLElement | null
    setSheet(mode)
  }, [])
  const closeSheet = useCallback(() => {
    setSheet(null)
    requestAnimationFrame(() => opener.current?.focus())
  }, [])

  function saved(text: string) {
    closeSheet()
    setNotice({ kind: 'ok', text })
    reload()
  }

  async function confirmDelete(name: string) {
    setDeleting(true)
    try {
      await removeContact(name)
      setNotice({ kind: 'ok', text: `Se eliminó a ${name}.` })
    } catch (error) {
      if (!(error instanceof ApiError)) throw error
      setNotice({ kind: 'error', text: `No se pudo eliminar a ${name}. ${error.message}` })
    } finally {
      setDeleting(false)
      setConfirming(null)
      reload()
    }
  }

  const searching = search.trim() !== ''
  const count = contacts.length

  return (
    <>
      <main className="page" inert={sheet !== null} aria-busy={loading}>
        <header className="masthead">
          <h1>Agenda</h1>
          <button type="button" className="solid" onClick={() => openSheet({ kind: 'create' })}>
            Nuevo contacto
          </button>
        </header>

        <div className="search">
          <label htmlFor="search">Buscar por nombre</label>
          <input
            id="search"
            type="search"
            value={query}
            autoComplete="off"
            onChange={(event) => setQuery(event.target.value)}
          />
        </div>

        <p className="count" role="status">
          {unreachable
            ? ''
            : searching
              ? `${count} ${count === 1 ? 'resultado' : 'resultados'}`
              : `${count} ${count === 1 ? 'contacto' : 'contactos'}`}
        </p>

        {unreachable ? (
          <div className="state" role="alert">
            <p className="state-title">No se pudo conectar con la API.</p>
            <p>
              Arráncala con <code>cargo run --features api</code> y comprueba que el{' '}
              <code>API_PORT</code> del archivo <code>.env</code> es el mismo que usa esta página.
            </p>
            <button type="button" className="solid" onClick={reload}>
              Reintentar
            </button>
          </div>
        ) : count === 0 && !loading ? (
          searching ? (
            <div className="state">
              <p className="state-title">Nadie coincide con «{search.trim()}».</p>
              <button type="button" className="outline-ink" onClick={() => setQuery('')}>
                Borrar la búsqueda
              </button>
            </div>
          ) : (
            <div className="state">
              <p className="state-title">Aún no hay contactos.</p>
              <button type="button" className="solid" onClick={() => openSheet({ kind: 'create' })}>
                Agregar el primero
              </button>
            </div>
          )
        ) : (
          <ContactList
            contacts={contacts}
            confirming={confirming}
            busy={deleting}
            onEdit={(contact) => openSheet({ kind: 'edit', contact })}
            onAskDelete={setConfirming}
            onCancelDelete={() => setConfirming(null)}
            onConfirmDelete={confirmDelete}
          />
        )}
      </main>

      <div className={notice ? `notice ${notice.kind}` : 'notice'} role="status" aria-live="polite">
        {notice?.text}
      </div>

      {sheet && <ContactSheet mode={sheet} onClose={closeSheet} onSaved={saved} />}
    </>
  )
}
