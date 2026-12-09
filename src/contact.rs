use std::fmt::Display;

#[derive(Debug, Clone)]
pub struct Contact {
    pub name: String,
    pub phone_number: String,
    pub email: String,
}

impl Contact {
    pub fn new(name: String, phone_number: String, email: String) -> Self {
        Self {
            name,
            phone_number,
            email,
        }
    }
}

impl Display for Contact {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "Name  : {}", self.name)?;
        writeln!(f, "Phone : {}", self.phone_number)?;
        writeln!(f, "Email : {}", self.email)?;
        Ok(())
    }
}
