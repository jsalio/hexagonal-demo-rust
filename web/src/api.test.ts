import { parseValidationMessage } from './api'

describe('parseValidationMessage', () => {
  it('splits one message per field and translates the known ones', () => {
    const { fields, general } = parseValidationMessage(
      'name: must not be blank; email: Value is required but was not provided',
    )
    expect(fields).toEqual({ name: 'No puede estar vacío.', email: 'Falta este dato.' })
    expect(general).toBeNull()
  })

  it('keeps messages that are not tied to a field as the general one', () => {
    const { fields, general } = parseValidationMessage('Contact already exists')
    expect(fields).toEqual({})
    expect(general).toBe('Ya existe un contacto con ese nombre.')
  })

  it('keeps an unknown reason untouched instead of hiding it', () => {
    const { fields } = parseValidationMessage('phone_number: Invalid input: expected string, received number')
    expect(fields.phone_number).toBe('Invalid input: expected string, received number')
  })
})
