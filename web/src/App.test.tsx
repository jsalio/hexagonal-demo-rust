import { render, screen, waitFor, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { App } from './App'
import type { Contact } from './types'

const ana: Contact = { name: 'Ana Pérez', phone_number: '809-555-0100', email: 'ana@mail.com' }
const alvaro: Contact = { name: 'Álvaro Núñez', phone_number: '809-555-0111', email: 'al@mail.com' }
const carlos: Contact = { name: 'Carlos Méndez', phone_number: '849-555-0177', email: 'c@mail.com' }

type Handler = (url: string, init?: RequestInit) => Response | Promise<Response>

function json(body: unknown, status = 200) {
  return new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } })
}

/** Replaces `fetch` with a fake API; every call is recorded as `METHOD url`. */
function fakeApi(handler: Handler) {
  const calls: string[] = []
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, init?: RequestInit) => {
      calls.push(`${init?.method ?? 'GET'} ${url}`)
      return handler(url, init)
    }),
  )
  return calls
}

afterEach(() => vi.unstubAllGlobals())

describe('App', () => {
  it('lists the contacts under one tab per initial', async () => {
    fakeApi(() => json([carlos, ana, alvaro]))
    render(<App />)

    expect(await screen.findByText('3 contactos')).toBeInTheDocument()
    const tabA = screen.getByRole('region', { name: 'Contactos con A' })
    expect(within(tabA).getAllByRole('listitem').map((li) => li.querySelector('.name')?.textContent)).toEqual([
      'Álvaro Núñez',
      'Ana Pérez',
    ])
    expect(screen.getByRole('region', { name: 'Contactos con C' })).toBeInTheDocument()
  })

  it('searches through the API instead of filtering in the browser', async () => {
    const calls = fakeApi((url) => json(url.includes('q=car') ? [carlos] : [ana, carlos]))
    render(<App />)
    await screen.findByText('2 contactos')

    await userEvent.type(screen.getByLabelText('Buscar por nombre'), 'car')

    expect(await screen.findByText('1 resultado')).toBeInTheDocument()
    expect(calls).toContain('GET /contacts?q=car')
  })

  it('shows what the API rejected next to each field and keeps the panel open', async () => {
    fakeApi((url, init) =>
      init?.method === 'POST'
        ? json({ error: 'name: must not be blank; email: Value is required but was not provided' }, 422)
        : json([]),
    )
    render(<App />)
    await userEvent.click(await screen.findByRole('button', { name: 'Agregar el primero' }))

    await userEvent.click(screen.getByRole('button', { name: 'Guardar contacto' }))

    const dialog = await screen.findByRole('dialog')
    expect(within(dialog).getByText('No puede estar vacío.')).toBeInTheDocument()
    expect(within(dialog).getByText('Falta este dato.')).toBeInTheDocument()
    expect(within(dialog).getByLabelText('Nombre')).toHaveAttribute('aria-invalid', 'true')
    expect(within(dialog).getByLabelText('Teléfono')).not.toHaveAttribute('aria-invalid')
  })

  it('creates a contact, closes the panel and reloads the list', async () => {
    let stored: Contact[] = []
    const calls = fakeApi((_url, init) => {
      if (init?.method === 'POST') {
        const created = JSON.parse(String(init.body)) as Contact
        stored = [created]
        return json(created, 201)
      }
      return json(stored)
    })
    render(<App />)
    await userEvent.click(await screen.findByRole('button', { name: 'Agregar el primero' }))

    await userEvent.type(screen.getByLabelText('Nombre'), '  Ana Pérez ')
    await userEvent.type(screen.getByLabelText('Teléfono'), '809-555-0100')
    await userEvent.type(screen.getByLabelText('Correo'), 'ana@mail.com')
    await userEvent.click(screen.getByRole('button', { name: 'Guardar contacto' }))

    expect(await screen.findByText('1 contacto')).toBeInTheDocument()
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
    expect(screen.getByText('Contacto guardado.')).toBeInTheDocument()
    expect(calls).toContain('POST /contacts')
    expect(stored[0].name).toBe('Ana Pérez') // trimmed before sending
  })

  it('locks the name when editing and sends only phone and email', async () => {
    const calls = fakeApi((_url, init) => (init?.method === 'PUT' ? json(ana) : json([ana])))
    render(<App />)
    await userEvent.click(await screen.findByRole('button', { name: 'Editar a Ana Pérez' }))

    expect(screen.getByLabelText('Nombre')).toBeDisabled()
    await userEvent.clear(screen.getByLabelText('Teléfono'))
    await userEvent.type(screen.getByLabelText('Teléfono'), '1')
    await userEvent.click(screen.getByRole('button', { name: 'Guardar cambios' }))

    await waitFor(() => expect(calls).toContain('PUT /contacts/Ana%20P%C3%A9rez'))
    const put = vi.mocked(fetch).mock.calls.find(([, init]) => init?.method === 'PUT')
    expect(JSON.parse(String(put?.[1]?.body))).toEqual({ phone_number: '1', email: 'ana@mail.com' })
  })

  it('asks before deleting and only deletes after the confirmation', async () => {
    let stored = [ana]
    const calls = fakeApi((_url, init) => {
      if (init?.method === 'DELETE') {
        stored = []
        return new Response(null, { status: 204 })
      }
      return json(stored)
    })
    render(<App />)
    await userEvent.click(await screen.findByRole('button', { name: 'Eliminar a Ana Pérez' }))

    expect(calls.some((call) => call.startsWith('DELETE'))).toBe(false)
    expect(screen.getByText('¿Eliminar a Ana Pérez?')).toBeInTheDocument()

    await userEvent.click(screen.getByRole('button', { name: 'Eliminar' }))

    expect(await screen.findByText('Aún no hay contactos.')).toBeInTheDocument()
    expect(calls).toContain('DELETE /contacts/Ana%20P%C3%A9rez')
    expect(screen.getByText('Se eliminó a Ana Pérez.')).toBeInTheDocument()
  })

  it('says how to start the API when it cannot be reached', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('Failed to fetch')))
    render(<App />)

    const alert = await screen.findByRole('alert')
    expect(alert).toHaveTextContent('No se pudo conectar con la API.')
    expect(alert).toHaveTextContent('cargo run --features api')
    expect(within(alert).getByRole('button', { name: 'Reintentar' })).toBeInTheDocument()
  })

  it('closes the panel with Escape even after a failed save', async () => {
    fakeApi((_url, init) => (init?.method === 'POST' ? json({ error: 'Contact already exists' }, 409) : json([])))
    render(<App />)
    await userEvent.click(await screen.findByRole('button', { name: 'Agregar el primero' }))
    await userEvent.type(screen.getByLabelText('Nombre'), 'Ana')
    await userEvent.click(screen.getByRole('button', { name: 'Guardar contacto' }))
    expect(await screen.findByText('Ya existe un contacto con ese nombre.')).toBeInTheDocument()

    await userEvent.keyboard('{Escape}')

    expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
  })
})
