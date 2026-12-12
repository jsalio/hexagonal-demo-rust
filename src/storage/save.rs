use crate::contact::Contact;

//Storage contract
pub trait IStorage {
    fn save(&self, contacts: &[Contact]) -> Result<(), String>;
    fn load(&self) -> Result<Vec<Contact>, String>;
}
