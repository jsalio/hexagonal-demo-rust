mod agenda;
mod contact;

use agenda::Agenda;
use contact::Contact;

fn main() {
    let mut agenda = Agenda::new();
    agenda.add_contact(Contact::new(
        String::from("a"),
        String::from("123456789"),
        String::from("sample@mail.com"),
    ));
    agenda.show_contact_list();
    println!("--------edit #1---------");
    agenda
        .edit(
            "a".to_string(),
            Contact {
                name: String::from("a"),
                phone_number: String::from("999999999"),
                email: String::from("new@mail.com"),
            },
        )
        .expect("Failed to edit contact");
    agenda.show_contact_list();
    println!("---------ADD #2------------");

    agenda.add_contact(Contact::new(
        String::from("b"),
        String::from("999999999"),
        String::from("new@mail.com"),
    ));
    agenda.show_contact_list();
    println!("---------Error planificado------------");
    if let Err(err) = agenda.edit(
        "zzz".to_string(),
        Contact {
            name: String::from("zzz"),
            phone_number: String::from("999999999"),
            email: String::from("new@mail.com"),
        },
    ) {
        println!("Error: {}", err);
    }
    agenda.show_contact_list();
}
