import type { Contact } from './types'

/** Contacts that share an initial, as on one tab of a printed directory. */
export interface Section {
  letter: string
  contacts: Contact[]
}

const collator = new Intl.Collator('es', { sensitivity: 'base' })

/** `Álvaro` and `Alma` share the tab `A`; digits and symbols go under `#`. */
export function letterOf(name: string): string {
  const first = name.trim().normalize('NFD').charAt(0).toUpperCase()
  return /^[A-Z]$/.test(first) ? first : '#'
}

export function groupByLetter(contacts: Contact[]): Section[] {
  const sorted = [...contacts].sort((a, b) => collator.compare(a.name, b.name))
  const sections: Section[] = []

  for (const contact of sorted) {
    const letter = letterOf(contact.name)
    const last = sections.at(-1)
    if (last?.letter === letter) {
      last.contacts.push(contact)
    } else {
      sections.push({ letter, contacts: [contact] })
    }
  }
  return sections
}
