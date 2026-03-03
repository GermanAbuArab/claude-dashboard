pub mod panels;

use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Style},
    text::Span,
    widgets::Paragraph,
    Frame,
};

use crate::app::App;

/// Top-level draw function — called every render cycle.
pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();

    // Vertical split: header | middle | bottom | statusbar
    let outer = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
        Constraint::Length(9),
        Constraint::Length(1),
    ])
    .split(area);

    panels::header::draw(frame, outer[0]);

    // Middle: sessions list | session detail
    let middle = Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(outer[1]);

    panels::sessions::draw(frame, middle[0], app);
    panels::detail::draw(frame, middle[1], app);

    // Bottom: context | sparkline | tokens
    let bottom = Layout::horizontal([
        Constraint::Length(18),
        Constraint::Fill(1),
        Constraint::Percentage(38),
    ])
    .split(outer[2]);

    panels::context::draw(frame, bottom[0], app);
    panels::sparkline::draw(frame, bottom[1], app);
    panels::tokens::draw(frame, bottom[2], app);

    // Status bar
    let help = Span::styled(
        "  q:quit  ↑↓/j/k:navigate  r:refresh  Tab:next session",
        Style::default().fg(Color::DarkGray),
    );
    frame.render_widget(Paragraph::new(help), outer[3]);
}
