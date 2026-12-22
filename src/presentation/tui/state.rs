use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::widgets::TableState;

use crate::{
    application::{
        ports::contact_base::ContactRepositoryStore,
        use_cases::contact::{
            create::{CreateContact, CreateContactUseCase},
            edit::{EditContact, EditContactUseCase},
            list::{ListContacts, ListContactsUseCase},
            remove::{RemoveContact, RemoveContactUseCase},
            search::{SearchContacts, SearchContactsUseCase},
        },
    },
    domain::contact::Contact,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormMode {
    Create,
    Edit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormField {
    Name,
    Phone,
    Email,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Screen {
    List,
    Search,
    Form(FormMode),
    ConfirmDelete { name: String, phone: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContactForm {
    pub name: String,
    pub phone: String,
    pub email: String,
    pub active: FormField,
    pub locked_name: bool,
    pub error: Option<String>,
}

impl ContactForm {
    pub fn empty_create() -> Self {
        Self {
            name: String::new(),
            phone: String::new(),
            email: String::new(),
            active: FormField::Name,
            locked_name: false,
            error: None,
        }
    }

    pub fn from_contact(contact: &Contact) -> Self {
        Self {
            name: contact.name.clone(),
            phone: contact.phone_number.clone(),
            email: contact.email.clone(),
            active: FormField::Phone,
            locked_name: true,
            error: None,
        }
    }

    fn next_field(&mut self) {
        self.active = match (self.locked_name, self.active) {
            (false, FormField::Name) => FormField::Phone,
            (_, FormField::Phone) => FormField::Email,
            (false, FormField::Email) => FormField::Name,
            (true, FormField::Email | FormField::Name) => FormField::Phone,
        };
    }

    fn prev_field(&mut self) {
        self.active = match (self.locked_name, self.active) {
            (false, FormField::Name) => FormField::Email,
            (false, FormField::Phone) => FormField::Name,
            (true, FormField::Phone) => FormField::Email,
            (_, FormField::Email) => FormField::Phone,
            (true, FormField::Name) => FormField::Email,
        };
    }

    fn active_value_mut(&mut self) -> Option<&mut String> {
        match self.active {
            FormField::Name if !self.locked_name => Some(&mut self.name),
            FormField::Name => None,
            FormField::Phone => Some(&mut self.phone),
            FormField::Email => Some(&mut self.email),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusMessage {
    pub text: String,
    pub is_error: bool,
}

impl StatusMessage {
    fn info(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: false,
        }
    }

    fn error(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            is_error: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    MoveUp,
    MoveDown,
    OpenCreate,
    OpenEdit,
    OpenDelete,
    OpenSearch,
    NextField,
    PrevField,
    InputChar(char),
    Backspace,
    Submit,
    Cancel,
    ConfirmYes,
    Quit,
}

/// Elm-style application state for the Ratatui presentation.
pub struct AppState<'a> {
    store: &'a mut dyn ContactRepositoryStore,
    screen: Screen,
    /// Contacts shown in the table: all of them, or those matching `search_query`.
    contacts: Vec<Contact>,
    /// How many contacts the store holds, whatever the search filter is.
    total: usize,
    table_state: TableState,
    search_query: String,
    form: Option<ContactForm>,
    status: Option<StatusMessage>,
    should_quit: bool,
}

impl<'a> AppState<'a> {
    /// Builds the state and loads the contacts. If the storage cannot be read, the table
    /// starts empty and the status bar shows the error; every later action reads the storage
    /// again, so nothing is hidden.
    pub fn new(store: &'a mut dyn ContactRepositoryStore) -> Self {
        let mut app = Self {
            store,
            screen: Screen::List,
            contacts: Vec::new(),
            total: 0,
            table_state: TableState::default(),
            search_query: String::new(),
            form: None,
            status: None,
            should_quit: false,
        };
        app.refresh_contacts();
        app
    }

    pub fn screen(&self) -> &Screen {
        &self.screen
    }

    pub fn contacts(&self) -> &[Contact] {
        &self.contacts
    }

    #[cfg(test)]
    pub fn selected_index(&self) -> Option<usize> {
        self.table_state.selected()
    }

    pub fn table_parts_mut(&mut self) -> (&[Contact], &mut TableState) {
        (&self.contacts, &mut self.table_state)
    }

    pub fn search_query(&self) -> &str {
        &self.search_query
    }

    pub fn form(&self) -> Option<&ContactForm> {
        self.form.as_ref()
    }

    pub fn status(&self) -> Option<&StatusMessage> {
        self.status.as_ref()
    }

    pub fn total_count(&self) -> usize {
        self.total
    }

    pub fn should_quit(&self) -> bool {
        self.should_quit
    }

    pub fn map_key(&self, key: KeyEvent) -> Option<Msg> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Some(Msg::Quit);
        }

        match &self.screen {
            Screen::List => match key.code {
                KeyCode::Char('q') | KeyCode::Esc => Some(Msg::Quit),
                KeyCode::Up | KeyCode::Char('k') => Some(Msg::MoveUp),
                KeyCode::Down | KeyCode::Char('j') => Some(Msg::MoveDown),
                KeyCode::Char('a') => Some(Msg::OpenCreate),
                KeyCode::Char('e') => Some(Msg::OpenEdit),
                KeyCode::Char('d') | KeyCode::Delete => Some(Msg::OpenDelete),
                KeyCode::Char('/') => Some(Msg::OpenSearch),
                _ => None,
            },
            Screen::Search => match key.code {
                KeyCode::Esc => Some(Msg::Cancel),
                KeyCode::Enter => Some(Msg::Submit),
                KeyCode::Up => Some(Msg::MoveUp),
                KeyCode::Down => Some(Msg::MoveDown),
                KeyCode::Backspace => Some(Msg::Backspace),
                KeyCode::Char(c) => Some(Msg::InputChar(c)),
                _ => None,
            },
            Screen::Form(_) => match key.code {
                KeyCode::Esc => Some(Msg::Cancel),
                KeyCode::Tab | KeyCode::Down => Some(Msg::NextField),
                KeyCode::BackTab | KeyCode::Up => Some(Msg::PrevField),
                KeyCode::Enter => Some(Msg::Submit),
                KeyCode::Backspace => Some(Msg::Backspace),
                KeyCode::Char(c) => Some(Msg::InputChar(c)),
                _ => None,
            },
            Screen::ConfirmDelete { .. } => match key.code {
                KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Enter => Some(Msg::ConfirmYes),
                KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => Some(Msg::Cancel),
                _ => None,
            },
        }
    }

    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Quit => self.should_quit = true,
            Msg::MoveUp => self.move_selection(-1),
            Msg::MoveDown => self.move_selection(1),
            Msg::OpenCreate => {
                self.form = Some(ContactForm::empty_create());
                self.screen = Screen::Form(FormMode::Create);
            }
            Msg::OpenEdit => {
                if let Some(contact) = self.selected_contact().cloned() {
                    self.form = Some(ContactForm::from_contact(&contact));
                    self.screen = Screen::Form(FormMode::Edit);
                } else {
                    self.status = Some(StatusMessage::error("No contact selected to edit"));
                }
            }
            Msg::OpenDelete => {
                if let Some(contact) = self.selected_contact() {
                    self.screen = Screen::ConfirmDelete {
                        name: contact.name.clone(),
                        phone: contact.phone_number.clone(),
                    };
                } else {
                    self.status = Some(StatusMessage::error("No contact selected to delete"));
                }
            }
            Msg::OpenSearch => {
                self.screen = Screen::Search;
            }
            Msg::NextField => {
                if let Some(form) = self.form.as_mut() {
                    form.next_field();
                }
            }
            Msg::PrevField => {
                if let Some(form) = self.form.as_mut() {
                    form.prev_field();
                }
            }
            Msg::InputChar(c) => self.handle_char(c),
            Msg::Backspace => self.handle_backspace(),
            Msg::Submit => self.handle_submit(),
            Msg::Cancel => self.handle_cancel(),
            Msg::ConfirmYes => self.handle_confirm_delete(),
        }
    }

    fn selected_contact(&self) -> Option<&Contact> {
        self.table_state
            .selected()
            .and_then(|idx| self.contacts.get(idx))
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.contacts.len();
        if len == 0 {
            self.table_state.select(None);
            return;
        }

        let current = self.table_state.selected().unwrap_or(0) as isize;
        let next = (current + delta).clamp(0, len as isize - 1) as usize;
        self.table_state.select(Some(next));
    }

    fn handle_char(&mut self, c: char) {
        match self.screen {
            Screen::Search => {
                self.search_query.push(c);
                self.refresh_contacts();
            }
            Screen::Form(_) => {
                if let Some(form) = self.form.as_mut() {
                    form.error = None;
                    if let Some(buf) = form.active_value_mut() {
                        buf.push(c);
                    }
                }
            }
            Screen::List | Screen::ConfirmDelete { .. } => {}
        }
    }

    fn handle_backspace(&mut self) {
        match self.screen {
            Screen::Search => {
                self.search_query.pop();
                self.refresh_contacts();
            }
            Screen::Form(_) => {
                if let Some(form) = self.form.as_mut() {
                    form.error = None;
                    if let Some(buf) = form.active_value_mut() {
                        buf.pop();
                    }
                }
            }
            Screen::List | Screen::ConfirmDelete { .. } => {}
        }
    }

    fn handle_submit(&mut self) {
        match self.screen {
            Screen::Search => {
                self.screen = Screen::List;
            }
            Screen::Form(mode) => self.submit_form(mode),
            Screen::List | Screen::ConfirmDelete { .. } => {}
        }
    }

    fn submit_form(&mut self, mode: FormMode) {
        let Some(form) = self.form.as_ref() else {
            return;
        };
        let name = form.name.clone();
        let phone = form.phone.clone();
        let email = form.email.clone();

        let result = match mode {
            FormMode::Create => CreateContact::new(name, phone, email, &mut *self.store).execute(),
            FormMode::Edit => EditContact::new(name, phone, email, &mut *self.store).execute(),
        };

        match result {
            Ok(contact) => {
                let action = match mode {
                    FormMode::Create => "added",
                    FormMode::Edit => "updated",
                };
                self.form = None;
                self.screen = Screen::List;
                // The success message goes first: if reloading the table fails, that error
                // replaces it instead of being hidden by it.
                self.status = Some(StatusMessage::info(format!(
                    "Contact '{}' {action}",
                    contact.name
                )));
                self.refresh_contacts();
                self.select_by_name(&contact.name);
            }
            Err(err) => {
                if let Some(form) = self.form.as_mut() {
                    form.error = Some(err.to_string());
                }
            }
        }
    }

    fn handle_cancel(&mut self) {
        match self.screen {
            Screen::Search => {
                self.search_query.clear();
                self.refresh_contacts();
                self.screen = Screen::List;
            }
            Screen::Form(_) => {
                self.form = None;
                self.screen = Screen::List;
            }
            Screen::ConfirmDelete { .. } => {
                self.screen = Screen::List;
            }
            Screen::List => {}
        }
    }

    fn handle_confirm_delete(&mut self) {
        let Screen::ConfirmDelete { name, .. } = &self.screen else {
            return;
        };
        let target = name.clone();
        match RemoveContact::new(target.clone(), &mut *self.store).execute() {
            Ok(()) => {
                self.screen = Screen::List;
                self.status = Some(StatusMessage::info(format!("Contact '{target}' deleted")));
                self.refresh_contacts();
            }
            Err(err) => {
                self.screen = Screen::List;
                self.status = Some(StatusMessage::error(err.to_string()));
            }
        }
    }

    /// Reloads the table from the store to pick up changes made by other processes, keeping
    /// the same contact selected (by name, not by position, because rows can appear or
    /// disappear above it). Does nothing while a form or a confirmation is open, so the
    /// user's work and any message on screen are not disturbed.
    pub fn refresh(&mut self) {
        if !matches!(self.screen, Screen::List | Screen::Search) {
            return;
        }
        let selected = self.selected_contact().map(|c| c.name.clone());
        self.refresh_contacts();
        if let Some(name) = selected {
            self.select_by_name(&name);
        }
    }

    /// Reloads the table (and the total) from the store. If the store cannot be read, the
    /// table is left as it was and the error goes to the status bar.
    fn refresh_contacts(&mut self) {
        let loaded = if self.search_query.is_empty() {
            ListContacts::new(&*self.store).execute()
        } else {
            SearchContacts::new(self.search_query.clone(), &*self.store).execute()
        };
        match loaded {
            Ok(contacts) => self.contacts = contacts,
            Err(err) => self.status = Some(StatusMessage::error(err.to_string())),
        }
        if let Ok(total) = self.store.count(&|_| true) {
            self.total = total;
        }

        if self.contacts.is_empty() {
            self.table_state.select(None);
        } else {
            let clamped = self
                .table_state
                .selected()
                .unwrap_or(0)
                .min(self.contacts.len() - 1);
            self.table_state.select(Some(clamped));
        }
    }

    fn select_by_name(&mut self, name: &str) {
        if let Some(pos) = self.contacts.iter().position(|c| c.name == name) {
            self.table_state.select(Some(pos));
        }
    }
}
