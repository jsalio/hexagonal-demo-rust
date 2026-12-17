import { groupByLetter, letterOf } from './directory'

const contact = (name: string) => ({ name, phone_number: '1', email: 'a@b.c' })

describe('groupByLetter', () => {
  it('sorts ignoring case and accents and groups by initial', () => {
    const sections = groupByLetter(['Beatriz', 'álvaro', 'Ana', 'Zoila'].map(contact))
    expect(sections.map((s) => [s.letter, s.contacts.map((c) => c.name)])).toEqual([
      ['A', ['álvaro', 'Ana']],
      ['B', ['Beatriz']],
      ['Z', ['Zoila']],
    ])
  })

  it('puts digits and symbols under #', () => {
    expect(letterOf('7 Eleven')).toBe('#')
    expect(letterOf('  ñandú')).toBe('N')
  })
})
