use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table},
};

use super::state::{AppState, ContactForm, FormField, FormMode, Screen};

pub fn render(app: &mut AppState<'_>, frame: &mut Frame) {
    let chunks = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(5),
        Constraint::Length(4),
    ])
    .split(frame.area());

    render_header(app, frame, chunks[0]);
    render_contacts_table(app, frame, chunks[1]);
    render_footer(app, frame, chunks[2]);

    match app.screen().clone() {
        Screen::Form(mode) => {
            if let Some(form) = app.form() {
                render_form_modal(mode, form, frame);
            }
        }
        Screen::ConfirmDelete { name, phone } => render_delete_modal(&name, &phone, frame),
        Screen::List | Screen::Search => {}
    }
}

fn render_header(app: &AppState<'_>, frame: &mut Frame, area: Rect) {
    let title = if app.search_query().is_empty() {
        format!(" Mini Agenda ({} contacts) ", app.total_count())
    } else {
        format!(
            " Mini Agenda ({} / {} contacts) ",
            app.contacts().len(),
            app.total_count()
        )
    };

    let search_line = match app.screen() {
        Screen::Search => Line::from(vec![
            Span::styled("Search: ", Style::default().fg(Color::Yellow)),
            Span::raw(app.search_query()),
            Span::styled("_", Style::default().fg(Color::Yellow)),
            Span::styled(
                "   [Enter] Keep filter  [Esc] Clear",
                Style::default().fg(Color::DarkGray),
            ),
        ]),
        _ if !app.search_query().is_empty() => Line::from(vec![
            Span::styled("Filter: ", Style::default().fg(Color::Cyan)),
            Span::raw(app.search_query()),
            Span::styled("   [/] Edit filter", Style::default().fg(Color::DarkGray)),
        ]),
        _ => Line::from(Span::styled(
            "Press [/] to filter contacts",
            Style::default().fg(Color::DarkGray),
        )),
    };

    let header =
        Paragraph::new(search_line).block(Block::default().borders(Borders::ALL).title(title));
    frame.render_widget(header, area);
}

fn render_contacts_table(app: &mut AppState<'_>, frame: &mut Frame, area: Rect) {
    let block = Block::default().borders(Borders::ALL).title(" Contacts ");

    if app.contacts().is_empty() {
        let empty_msg = if app.search_query().is_empty() {
            "No contacts yet. Press [a] to add your first contact."
        } else {
            "No contacts match the current filter."
        };
        let empty = Paragraph::new(empty_msg)
            .style(Style::default().fg(Color::DarkGray))
            .centered()
            .block(block);
        frame.render_widget(empty, area);
        return;
    }

    let header = Row::new(["Name", "Phone", "Email"])
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .bottom_margin(1);

    let (contacts, table_state) = app.table_parts_mut();

    let rows = contacts.iter().map(|contact| {
        Row::new([
            Cell::from(contact.name.as_str()),
            Cell::from(contact.phone_number.as_str()),
            Cell::from(contact.email.as_str()),
        ])
    });

    let table = Table::new(
        rows,
        [
            Constraint::Percentage(30),
            Constraint::Percentage(25),
            Constraint::Percentage(45),
        ],
    )
    .header(header)
    .block(block)
    .row_highlight_style(
        Style::default()
            .bg(Color::DarkGray)
            .fg(Color::White)
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol("> ");

    frame.render_stateful_widget(table, area, table_state);
}

fn render_footer(app: &AppState<'_>, frame: &mut Frame, area: Rect) {
    let shortcuts = Line::from(Span::styled(
        "[↑/↓] Move  [a] Add  [e] Edit  [d] Delete  [/] Search  [q] Quit",
        Style::default().fg(Color::Gray),
    ));

    let status_line = match app.status() {
        Some(status) if status.is_error => Line::from(Span::styled(
            format!("Error: {}", status.text),
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Some(status) => Line::from(Span::styled(
            status.text.as_str(),
            Style::default().fg(Color::Green),
        )),
        None => Line::from(Span::styled("Ready", Style::default().fg(Color::DarkGray))),
    };

    let footer =
        Paragraph::new(vec![shortcuts, status_line]).block(Block::default().borders(Borders::ALL));
    frame.render_widget(footer, area);
}

fn render_form_modal(mode: FormMode, form: &ContactForm, frame: &mut Frame) {
    let area = centered_rect(64, 12, frame.area());
    frame.render_widget(Clear, area);

    let title = match mode {
        FormMode::Create => " New Contact ",
        FormMode::Edit => " Edit Contact ",
    };

    let field_line = |label: &str, value: &str, field: FormField, locked: bool| {
        let is_active = form.active == field;
        let marker = if is_active { "> " } else { "  " };
        let label_style = if is_active {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::Cyan)
        };
        let mut spans = vec![
            Span::styled(marker, label_style),
            Span::styled(format!("{label:<6}: "), label_style),
            Span::raw(value.to_string()),
        ];
        if is_active && !locked {
            spans.push(Span::styled("_", Style::default().fg(Color::Yellow)));
        } else if locked {
            spans.push(Span::styled(
                " [locked]",
                Style::default().fg(Color::DarkGray),
            ));
        }
        Line::from(spans)
    };

    let error_line = match &form.error {
        Some(err) => Line::from(Span::styled(
            format!("Error: {err}"),
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        None => Line::from(""),
    };

    let lines = vec![
        Line::from(""),
        field_line("Name", &form.name, FormField::Name, form.locked_name),
        field_line("Phone", &form.phone, FormField::Phone, false),
        field_line("Email", &form.email, FormField::Email, false),
        Line::from(""),
        error_line,
        Line::from(""),
        Line::from(Span::styled(
            "[Tab] Next field   [Enter] Save   [Esc] Cancel",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let modal = Paragraph::new(lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(Color::Yellow)),
    );
    frame.render_widget(modal, area);
}

fn render_delete_modal(name: &str, phone: &str, frame: &mut Frame) {
    let area = centered_rect(54, 7, frame.area());
    frame.render_widget(Clear, area);

    let lines = vec![
        Line::from(""),
        Line::from(format!("Delete \"{name}\" ({phone})?")),
        Line::from(""),
        Line::from(Span::styled(
            "[Enter / y] Confirm       [Esc / n] Cancel",
            Style::default().fg(Color::DarkGray),
        )),
    ];

    let modal = Paragraph::new(lines).centered().block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Delete Contact ")
            .border_style(Style::default().fg(Color::Red)),
    );
    frame.render_widget(modal, area);
}

fn centered_rect(percent_x: u16, height: u16, area: Rect) -> Rect {
    let modal_height = height.min(area.height);
    let vertical = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(modal_height),
        Constraint::Fill(1),
    ])
    .split(area);

    let side = (100u16.saturating_sub(percent_x)) / 2;
    let horizontal = Layout::horizontal([
        Constraint::Percentage(side),
        Constraint::Percentage(percent_x),
        Constraint::Percentage(side),
    ])
    .split(vertical[1]);

    horizontal[1]
}
