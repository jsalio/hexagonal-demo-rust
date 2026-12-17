import type { Contact, ContactDetails, FieldName } from './types'

/** A failed call, already turned into something the UI can show next to the right field. */
export class ApiError extends Error {
  /** HTTP status, or 0 when the API could not be reached at all. */
  readonly status: number
  /** Messages for the fields the API complained about. */
  readonly fields: Partial<Record<FieldName, string>>

  constructor(status: number, message: string, fields: Partial<Record<FieldName, string>> = {}) {
    super(message)
    this.status = status
    this.fields = fields
  }

  get unreachable(): boolean {
    return this.status === 0
  }
}

const FIELDS: FieldName[] = ['name', 'phone_number', 'email']

const KNOWN_MESSAGES: Record<string, string> = {
  'must not be blank': 'No puede estar vacío.',
  'Value is required but was not provided': 'Falta este dato.',
  'Contact already exists': 'Ya existe un contacto con ese nombre.',
  'Contact not found': 'Ese contacto ya no existe.',
  'Internal server error': 'La API falló al guardar. Revisa su registro e inténtalo de nuevo.',
}

function translate(message: string): string {
  return KNOWN_MESSAGES[message] ?? message
}

/**
 * Splits the API's `name: must not be blank; email: Value is required...` into one message
 * per field. Anything that is not `field: reason` is returned as the general message.
 */
export function parseValidationMessage(raw: string): {
  fields: Partial<Record<FieldName, string>>
  general: string | null
} {
  const fields: Partial<Record<FieldName, string>> = {}
  const rest: string[] = []

  for (const part of raw.split('; ')) {
    const separator = part.indexOf(': ')
    const field = part.slice(0, separator) as FieldName
    if (separator > 0 && FIELDS.includes(field)) {
      fields[field] = translate(part.slice(separator + 2))
    } else {
      rest.push(translate(part))
    }
  }
  return { fields, general: rest.length > 0 ? rest.join(' ') : null }
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  let response: Response
  try {
    response = await fetch(path, init)
  } catch (error) {
    if (error instanceof DOMException && error.name === 'AbortError') throw error
    throw new ApiError(0, 'No se pudo conectar con la API.')
  }

  if (!response.ok) {
    // Every error the API produces is `{"error": "<message>"}`; a proxy failure is not.
    const body = await response.json().catch(() => null)
    const raw: string | undefined = body?.error
    if (raw === undefined) {
      throw new ApiError(0, 'No se pudo conectar con la API.')
    }
    const { fields, general } = parseValidationMessage(raw)
    // A duplicate name is reported by the API as a general error, but it belongs to the field.
    if (response.status === 409 && general) {
      throw new ApiError(response.status, general, { ...fields, name: general })
    }
    throw new ApiError(response.status, general ?? 'Revisa los datos.', fields)
  }

  return response.status === 204 ? (undefined as T) : ((await response.json()) as T)
}

const jsonHeaders = { 'content-type': 'application/json' }
const contactPath = (name: string) => `/contacts/${encodeURIComponent(name)}`

export function listContacts(query: string, signal?: AbortSignal): Promise<Contact[]> {
  const search = query.trim() === '' ? '' : `?q=${encodeURIComponent(query.trim())}`
  return request<Contact[]>(`/contacts${search}`, { signal })
}

export function createContact(contact: Contact): Promise<Contact> {
  return request<Contact>('/contacts', {
    method: 'POST',
    headers: jsonHeaders,
    body: JSON.stringify(contact),
  })
}

export function editContact(name: string, details: ContactDetails): Promise<Contact> {
  return request<Contact>(contactPath(name), {
    method: 'PUT',
    headers: jsonHeaders,
    body: JSON.stringify(details),
  })
}

export function removeContact(name: string): Promise<void> {
  return request<void>(contactPath(name), { method: 'DELETE' })
}
