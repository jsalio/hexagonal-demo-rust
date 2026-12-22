use std::fmt::Display;

/// Represents a single contact with name, phone number, and email address.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Contact {
    /// identifier of the contact
    pub id: i32,
    /// Name of contact
    pub name: String,
    /// Phone pf the contact
    pub phone_number: String,
    /// Email of contact
    pub email: String,
}

impl Contact {
    /// Create a new contact struct
    pub fn new(name: String, phone_number: String, email: String) -> Self {
        Self {
            id: 0,
            name,
            phone_number,
            email,
        }
    }
}

impl Display for Contact {
    /// Format the contact struct
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Name  : {}", self.name)?;
        writeln!(f, "Phone : {}", self.phone_number)?;
        writeln!(f, "Email : {}", self.email)?;
        Ok(())
    }
}
