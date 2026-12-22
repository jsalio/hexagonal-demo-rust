use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    domain::{contact::Contact, error::StorageError},
    presentation::tui::state::{AppState, FormField, FormMode, Msg, Screen},
    unit_test::helpers::stub_storage::StubStorage,
};

fn agenda_with(initial: Vec<Contact>) -> StubStorage {
    StubStorage {
        contacts: initial,
        ..Default::default()
    }
}

fn contact(name: &str, phone: &str, email: &str) -> Contact {
    Contact::new(name.into(), phone.into(), email.into())
}

fn type_text(app: &mut AppState<'_>, text: &str) {
    for ch in text.chars() {
        app.update(Msg::InputChar(ch));
    }
}

#[test]
fn when_initialized_with_contacts_first_row_is_selected() {
    let mut stub = agenda_with(vec![
        contact("Jorge", "111", "jorge@mail.com"),
        contact("Ana", "222", "ana@mail.com"),
    ]);
    let app = AppState::new(&mut stub);

    assert_eq!(app.contacts().len(), 2);
    assert_eq!(app.selected_index(), Some(0));
    assert_eq!(app.screen(), &Screen::List);
}

#[test]
fn when_moving_selection_it_clamps_within_bounds() {
    let mut stub = agenda_with(vec![
        contact("Jorge", "111", "jorge@mail.com"),
        contact("Ana", "222", "ana@mail.com"),
    ]);
    let mut app = AppState::new(&mut stub);

    app.update(Msg::MoveUp);
    assert_eq!(app.selected_index(), Some(0));

    app.update(Msg::MoveDown);
    assert_eq!(app.selected_index(), Some(1));

    app.update(Msg::MoveDown);
    assert_eq!(app.selected_index(), Some(1));
}

#[test]
fn when_searching_it_filters_live_and_esc_clears_filter() {
    let mut agenda = agenda_with(vec![
        contact("Jorge", "111", "jorge@mail.com"),
        contact("Ana", "222", "ana@mail.com"),
    ]);
    let mut app = AppState::new(&mut agenda);

    app.update(Msg::OpenSearch);
    assert_eq!(app.screen(), &Screen::Search);

    type_text(&mut app, "an");
    assert_eq!(app.contacts().len(), 1);
    assert_eq!(app.contacts()[0].name, "Ana");

    app.update(Msg::Cancel);
    assert_eq!(app.screen(), &Screen::List);
    assert_eq!(app.search_query(), "");
    assert_eq!(app.contacts().len(), 2);
}

#[test]
fn when_searching_the_total_still_counts_every_contact() {
    let mut agenda = agenda_with(vec![
        contact("Jorge", "111", "jorge@mail.com"),
        contact("Ana", "222", "ana@mail.com"),
    ]);
    let mut app = AppState::new(&mut agenda);

    app.update(Msg::OpenSearch);
    type_text(&mut app, "an");

    assert_eq!(app.contacts().len(), 1);
    assert_eq!(app.total_count(), 2);
}

#[test]
fn when_the_storage_cannot_be_read_the_table_is_empty_and_the_status_shows_the_error() {
    let mut stub = StubStorage {
        read_error: Some(StorageError::Io("disk full".into())),
        ..Default::default()
    };

    let app = AppState::new(&mut stub);

    assert!(app.contacts().is_empty());
    let status = app.status().expect("the error is shown");
    assert!(status.is_error);
    assert!(status.text.contains("disk full"), "{}", status.text);
}

#[test]
fn when_creating_valid_contact_it_persists_and_returns_to_list() {
    let mut agenda = agenda_with(vec![]);
    let mut app = AppState::new(&mut agenda);

    app.update(Msg::OpenCreate);
    assert_eq!(app.screen(), &Screen::Form(FormMode::Create));

    type_text(&mut app, "Carlos");
    app.update(Msg::NextField);
    type_text(&mut app, "555");
    app.update(Msg::NextField);
    type_text(&mut app, "carlos@mail.com");
    app.update(Msg::Submit);

    assert_eq!(app.screen(), &Screen::List);
    assert_eq!(app.contacts().len(), 1);
    assert_eq!(app.contacts()[0].name, "Carlos");
    assert!(!app.status().unwrap().is_error);
}

#[test]
fn when_creating_with_empty_phone_it_keeps_form_open_with_error() {
    let mut agenda = agenda_with(vec![]);
    let mut app = AppState::new(&mut agenda);

    app.update(Msg::OpenCreate);
    type_text(&mut app, "Carlos");
    app.update(Msg::NextField);
    app.update(Msg::NextField);
    type_text(&mut app, "carlos@mail.com");
    app.update(Msg::Submit);

    assert_eq!(app.screen(), &Screen::Form(FormMode::Create));
    assert_eq!(app.form().unwrap().error.as_deref(), Some("Phone is empty"));
    assert_eq!(app.form().unwrap().name, "Carlos");
    assert_eq!(app.total_count(), 0);
}

#[test]
fn when_editing_selected_contact_name_is_locked_and_changes_apply() {
    let mut agenda = agenda_with(vec![contact("Jorge", "111", "old@mail.com")]);
    let mut app = AppState::new(&mut agenda);

    app.update(Msg::OpenEdit);
    assert_eq!(app.screen(), &Screen::Form(FormMode::Edit));
    let form = app.form().unwrap();
    assert!(form.locked_name);
    assert_eq!(form.active, FormField::Phone);

    app.update(Msg::NextField);
    for _ in 0.."old@mail.com".len() {
        app.update(Msg::Backspace);
    }
    type_text(&mut app, "new@mail.com");
    app.update(Msg::Submit);

    assert_eq!(app.screen(), &Screen::List);
    assert_eq!(app.contacts()[0].email, "new@mail.com");
}

#[test]
fn when_deleting_contact_confirmation_removes_it_and_cancel_keeps_it() {
    let mut agenda = agenda_with(vec![contact("Jorge", "111", "jorge@mail.com")]);
    let mut app = AppState::new(&mut agenda);

    app.update(Msg::OpenDelete);
    assert!(matches!(app.screen(), Screen::ConfirmDelete { .. }));
    app.update(Msg::Cancel);
    assert_eq!(app.screen(), &Screen::List);
    assert_eq!(app.contacts().len(), 1);

    app.update(Msg::OpenDelete);
    app.update(Msg::ConfirmYes);
    assert_eq!(app.screen(), &Screen::List);
    assert!(app.contacts().is_empty());
}

#[test]
fn when_ctrl_c_is_pressed_map_key_returns_quit() {
    let mut agenda = agenda_with(vec![]);
    let app = AppState::new(&mut agenda);
    let key = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);

    assert_eq!(app.map_key(key), Some(Msg::Quit));
}

// ---------- refreshing on its own ----------

mod refresh {
    use super::{contact, type_text};
    use crate::application::ports::repository_base::WriteOperations;
    use crate::infrastructure::storage::db::contact_store::SqliteContactStore;
    use crate::presentation::tui::state::{AppState, Msg};
    use crate::unit_test::helpers::temp_file::TempFile;

    fn two_connections(name: &str) -> (TempFile, SqliteContactStore, SqliteContactStore) {
        let file = TempFile::new(name, "sqlite");
        let tui = SqliteContactStore::new(&file.path_str()).unwrap();
        let other_process = SqliteContactStore::new(&file.path_str()).unwrap();
        (file, tui, other_process)
    }

    #[test]
    fn it_shows_contacts_created_by_another_process() {
        let (_file, mut tui, mut other) = two_connections("tui_refresh_new");
        let mut app = AppState::new(&mut tui);
        assert!(app.contacts().is_empty());

        other.save(&contact("Ana", "111", "ana@mail.com")).unwrap();
        app.refresh();

        assert_eq!(app.contacts().len(), 1);
        assert_eq!(app.total_count(), 1);
    }

    #[test]
    fn it_keeps_the_same_contact_selected_when_rows_appear_above_it() {
        let (_file, mut tui, mut other) = two_connections("tui_refresh_selection");
        tui_save(&mut other, "Beto");
        tui_save(&mut other, "Carlos");
        let mut app = AppState::new(&mut tui);
        app.update(Msg::MoveDown);
        assert_eq!(app.contacts()[app.selected_index().unwrap()].name, "Carlos");

        other.delete_one(&|c| c.name == "Beto").unwrap();
        tui_save(&mut other, "Ana");
        app.refresh();

        let selected = &app.contacts()[app.selected_index().unwrap()];
        assert_eq!(selected.name, "Carlos");
    }

    #[test]
    fn it_keeps_the_active_search_filter() {
        let (_file, mut tui, mut other) = two_connections("tui_refresh_filter");
        tui_save(&mut other, "Ana");
        let mut app = AppState::new(&mut tui);
        app.update(Msg::OpenSearch);
        type_text(&mut app, "an");

        tui_save(&mut other, "Bruno");
        tui_save(&mut other, "Mariana");
        app.refresh();

        let names: Vec<_> = app.contacts().iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Ana", "Mariana"]);
        assert_eq!(app.total_count(), 3);
    }

    #[test]
    fn it_does_nothing_while_a_form_is_open() {
        let (_file, mut tui, mut other) = two_connections("tui_refresh_form");
        let mut app = AppState::new(&mut tui);
        app.update(Msg::OpenCreate);

        tui_save(&mut other, "Ana");
        app.refresh();

        assert!(app.contacts().is_empty());
    }

    fn tui_save(store: &mut SqliteContactStore, name: &str) {
        store.save(&contact(name, "111", "x@mail.com")).unwrap();
    }
}
