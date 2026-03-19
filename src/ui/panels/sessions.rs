use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
    Frame,
};

use crate::app::App;
use crate::utils::format::truncate;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let items: Vec<ListItem> = app
        .sessions
        .iter()
        .map(|s| {
            let bullet = if s.is_active { "●" } else { "◌" };
            let bullet_style = if s.is_active {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::DarkGray)
            };

            // Profile badge
            let profile_label = if s.profile.is_empty() {
                "default"
            } else {
                &s.profile
            };
            let profile_color = match profile_label {
                "roku" => Color::Magenta,
                "personal" => Color::Red,
                "blend" => Color::LightBlue,
                _ => Color::Gray,
            };
            let badge = format!("[{}] ", profile_label);

            let max_label = area.width.saturating_sub(6 + badge.len() as u16) as usize;
            let label = truncate(&s.label, max_label);

            let line = Line::from(vec![
                Span::styled(format!("{} ", bullet), bullet_style),
                Span::styled(badge, Style::default().fg(profile_color)),
                Span::raw(label),
            ]);
            ListItem::new(line)
        })
        .collect();

    let block = Block::default()
        .title(" Active Sessions ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("► ");

    let mut state = ListState::default();
    if !app.sessions.is_empty() {
        state.select(Some(app.selected));
    }

    frame.render_stateful_widget(list, area, &mut state);
}
