import { useEffect, useId, useRef, useState, type FormEvent } from 'react'
import { ApiError, createContact, editContact } from './api'
import type { Contact, FieldName } from './types'

export type SheetMode = { kind: 'create' } | { kind: 'edit'; contact: Contact }

interface Props {
  mode: SheetMode
  onClose: () => void
  onSaved: (message: string) => void
}

type Values = Record<FieldName, string>
type Errors = Partial<Record<FieldName, string>>

export function ContactSheet({ mode, onClose, onSaved }: Props) {
  const editing = mode.kind === 'edit'
  const [values, setValues] = useState<Values>({
    name: editing ? mode.contact.name : '',
    phone_number: editing ? mode.contact.phone_number : '',
    email: editing ? mode.contact.email : '',
  })
  const [errors, setErrors] = useState<Errors>({})
  const [general, setGeneral] = useState<string | null>(null)
  const [saving, setSaving] = useState(false)
  const firstField = useRef<HTMLInputElement>(null)
  const sheet = useRef<HTMLDivElement>(null)
  const titleId = useId()

  // Move focus into the panel. Giving it back on close is the opener's job (see `App`).
  useEffect(() => {
    firstField.current?.focus()
  }, [])

  // Escape is listened for on the document: while a request is in flight the focused button is
  // disabled, focus falls back to the page, and a handler on the panel would never see the key.
  useEffect(() => {
    function closeOnEscape(event: KeyboardEvent) {
      if (event.key === 'Escape') onClose()
    }
    document.addEventListener('keydown', closeOnEscape)
    return () => document.removeEventListener('keydown', closeOnEscape)
  }, [onClose])

  // After a rejected save, put the cursor on the first field that needs attention.
  useEffect(() => {
    sheet.current?.querySelector<HTMLElement>('[aria-invalid="true"]')?.focus()
  }, [errors])

  function change(field: FieldName, value: string) {
    setValues((current) => ({ ...current, [field]: value }))
    setErrors((current) => ({ ...current, [field]: undefined }))
  }

  async function submit(event: FormEvent) {
    event.preventDefault()
    setSaving(true)
    setErrors({})
    setGeneral(null)

    const phone_number = values.phone_number.trim()
    const email = values.email.trim()
    try {
      if (mode.kind === 'edit') {
        await editContact(mode.contact.name, { phone_number, email })
        onSaved('Cambios guardados.')
      } else {
        await createContact({ name: values.name.trim(), phone_number, email })
        onSaved('Contacto guardado.')
      }
    } catch (error) {
      if (!(error instanceof ApiError)) throw error
      setErrors(error.fields)
      // Field messages sit next to their fields; only show the general line when there are none.
      setGeneral(Object.keys(error.fields).length === 0 ? error.message : null)
      setSaving(false)
    }
  }

  return (
    <div
      className="backdrop"
      onClick={(event) => {
        if (event.target === event.currentTarget) onClose()
      }}
    >
      <div
        ref={sheet}
        className="sheet"
        role="dialog"
        aria-modal="true"
        aria-labelledby={titleId}
      >
        <h2 id={titleId}>{editing ? `Editar a ${mode.contact.name}` : 'Nuevo contacto'}</h2>

        <form onSubmit={submit} noValidate>
          <Field
            id="name"
            label="Nombre"
            value={values.name}
            error={errors.name}
            disabled={editing}
            hint={editing ? 'El nombre identifica al contacto y no se puede cambiar.' : undefined}
            inputRef={editing ? undefined : firstField}
            onChange={(value) => change('name', value)}
          />
          <Field
            id="phone_number"
            label="Teléfono"
            type="tel"
            value={values.phone_number}
            error={errors.phone_number}
            inputRef={editing ? firstField : undefined}
            onChange={(value) => change('phone_number', value)}
          />
          <Field
            id="email"
            label="Correo"
            type="email"
            value={values.email}
            error={errors.email}
            onChange={(value) => change('email', value)}
          />

          {general && (
            <p className="form-error" role="alert">
              {general}
            </p>
          )}

          <div className="sheet-actions">
            <button type="submit" className="solid" disabled={saving}>
              {saving ? 'Guardando…' : editing ? 'Guardar cambios' : 'Guardar contacto'}
            </button>
            <button type="button" className="outline" onClick={onClose}>
              Cancelar
            </button>
          </div>
        </form>
      </div>
    </div>
  )
}

interface FieldProps {
  id: FieldName
  label: string
  value: string
  error?: string
  hint?: string
  type?: string
  disabled?: boolean
  inputRef?: React.Ref<HTMLInputElement>
  onChange: (value: string) => void
}

function Field({ id, label, value, error, hint, type = 'text', disabled, inputRef, onChange }: FieldProps) {
  const describedBy = [error && `${id}-error`, hint && `${id}-hint`].filter(Boolean).join(' ')
  return (
    <div className="field">
      <label htmlFor={id}>{label}</label>
      <input
        id={id}
        ref={inputRef}
        type={type}
        value={value}
        disabled={disabled}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy || undefined}
        autoComplete="off"
        onChange={(event) => onChange(event.target.value)}
      />
      {hint && (
        <p className="hint" id={`${id}-hint`}>
          {hint}
        </p>
      )}
      {error && (
        <p className="field-error" id={`${id}-error`}>
          {error}
        </p>
      )}
    </div>
  )
}
