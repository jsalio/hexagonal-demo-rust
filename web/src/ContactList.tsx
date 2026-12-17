import { groupByLetter } from './directory'
import type { Contact } from './types'

interface Props {
  contacts: Contact[]
  /** Name of the contact whose deletion is waiting for confirmation, if any. */
  confirming: string | null
  busy: boolean
  onEdit: (contact: Contact) => void
  onAskDelete: (name: string) => void
  onCancelDelete: () => void
  onConfirmDelete: (name: string) => void
}

export function ContactList({
  contacts,
  confirming,
  busy,
  onEdit,
  onAskDelete,
  onCancelDelete,
  onConfirmDelete,
}: Props) {
  return (
    <div className="directory">
      {groupByLetter(contacts).map(({ letter, contacts: entries }) => (
        <section className="letter" key={letter} aria-label={`Contactos con ${letter}`}>
          <h2 className="tab">{letter}</h2>
          <ul className="entries">
            {entries.map((contact) => {
              const asking = confirming === contact.name
              return (
                <li className={asking ? 'entry asking' : 'entry'} key={contact.name}>
                  <div className="line">
                    <span className="name">{contact.name}</span>
                    <span className="leader" aria-hidden="true" />
                    <a className="phone" href={`tel:${contact.phone_number}`}>
                      {contact.phone_number}
                    </a>
                  </div>
                  <div className="sub">
                    <a className="email" href={`mailto:${contact.email}`}>
                      {contact.email}
                    </a>
                    {asking ? (
                      <span className="actions confirm" role="group" aria-label="Confirmar">
                        <span>¿Eliminar a {contact.name}?</span>
                        <button
                          type="button"
                          className="danger"
                          disabled={busy}
                          onClick={() => onConfirmDelete(contact.name)}
                        >
                          Eliminar
                        </button>
                        <button type="button" className="plain" onClick={onCancelDelete}>
                          Cancelar
                        </button>
                      </span>
                    ) : (
                      <span className="actions">
                        <button
                          type="button"
                          className="plain"
                          aria-label={`Editar a ${contact.name}`}
                          onClick={() => onEdit(contact)}
                        >
                          Editar
                        </button>
                        <button
                          type="button"
                          className="plain"
                          aria-label={`Eliminar a ${contact.name}`}
                          onClick={() => onAskDelete(contact.name)}
                        >
                          Eliminar
                        </button>
                      </span>
                    )}
                  </div>
                </li>
              )
            })}
          </ul>
        </section>
      ))}
    </div>
  )
}
