use crate::contact::Contact;

//Storage contract
pub trait IStorage {
    fn save(&self, contacts: &[Contact]) -> Option<()>;
    fn load(&self) -> Result<Vec<Contact>, String>;
}
