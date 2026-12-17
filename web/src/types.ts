/** A contact exactly as the API sends it. */
export interface Contact {
  name: string
  phone_number: string
  email: string
}

/** What `PUT /contacts/{name}` replaces: the name comes from the path and never changes. */
export type ContactDetails = Omit<Contact, 'name'>

export type FieldName = keyof Contact
