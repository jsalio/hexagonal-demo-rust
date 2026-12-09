#[derive(Debug)]
struct Contact {
    name: String,
    phone_number: String,
    email: String,
}

fn add_contact(agenda: &mut Vec<Contact>, contact: Contact) {
    agenda.push(contact);
}

fn display_contact(contact: &Contact) {
    println!("Name  : {}", contact.name);
    println!("Phone : {}", contact.phone_number);
    println!("Email : {}", contact.email);
}

fn show_contact_list(agenda: &[Contact]) {
    for contact in agenda.iter() {
        display_contact(contact);
    }
}

fn edit(agenda: &mut [Contact], contact: Contact) {
    for c_contact in agenda.iter_mut() {
        if c_contact.name == contact.name {
            c_contact.phone_number = contact.phone_number;
            c_contact.email = contact.email;
            break;
        }
    }
}

fn main() {
    let mut agenda: Vec<Contact> = vec![];
    agenda.push(Contact {
        name: String::from("a"),
        phone_number: String::from("123456789"),
        email: String::from("sample@mail.com"),
    });

    show_contact_list(&agenda);

    println!("------------");

    add_contact(
        &mut agenda,
        Contact {
            name: String::from("Jorge"),
            phone_number: String::from("123789456"),
            email: String::from(""),
        },
    );

    show_contact_list(&agenda);
    println!("----------------------");
    edit(
        &mut agenda,
        Contact {
            name: String::from("Jorge"),
            phone_number: String::from("000000000"),
            email: String::from(""),
        },
    );
    show_contact_list(&agenda);
}
