mod agenda;
mod contact;
mod enums;

#[cfg(test)]
mod unit_test;

use agenda::Agenda;
use contact::Contact;

fn main() {
    let mut agenda = Agenda::new();
    if let Err(err) = agenda.add_contact(Contact::new(
        String::from("a"),
        String::from("123456789"),
        String::from("sample@mail.com"),
    )) {
        println!("Error: {}", err);
    }
    agenda.show_contact_list();
    println!("--------edit #1---------");
    agenda
        .edit(
            "a",
            Contact {
                name: String::from("a"),
                phone_number: String::from("999999999"),
                email: String::from("new@mail.com"),
            },
        )
        .expect("Failed to edit contact");
    agenda.show_contact_list();
    println!("---------ADD #2------------");

    if let Err(err) = agenda.add_contact(Contact::new(
        String::from("b"),
        String::from("999999999"),
        String::from("new@mail.com"),
    )) {
        println!("Error: {}", err);
    }
    agenda.show_contact_list();
    println!("---------Error planificado------------");
    if let Err(err) = agenda.edit(
        "zzz",
        Contact {
            name: String::from("zzz"),
            phone_number: String::from("999999999"),
            email: String::from("new@mail.com"),
        },
    ) {
        println!("Error: {}", err);
    }
    agenda.show_contact_list();
    println!("---------Error planificado al actualizar------------");
    if let Err(err) = agenda.edit(
        "a",
        Contact {
            name: String::from("abc"),
            phone_number: String::from("999999999"),
            email: String::from("new@mail.com"),
        },
    ) {
        println!("Error: {}", err);
    }
    agenda.show_contact_list();
    println!("-----------------Intento de duplicacion-------------");
    if let Err(err) = agenda.add_contact(Contact::new(
        String::from("b"),
        String::from("999999999"),
        String::from("new@mail.com"),
    )) {
        println!("Error: {}", err);
    }
    agenda.show_contact_list();
    println!("{}", agenda.count());
    println!("--------get_contact---------");
    println!("{:?}", agenda.get_contact("a"));
}
