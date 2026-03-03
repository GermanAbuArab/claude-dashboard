use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Sparkline},
    Frame,
};

use crate::app::App;
use crate::data::stats::last_n_days;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" 7-Day Activity ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let days = last_n_days(&app.stats, 7);
    if days.is_empty() {
        let empty = Paragraph::new("No data").style(Style::default().fg(Color::DarkGray));
        frame.render_widget(empty, inner);
        return;
    }

    let msg_data: Vec<u64> = days.iter().map(|d| d.message_count).collect();
    let sess_data: Vec<u64> = days.iter().map(|d| d.session_count).collect();

    // Date range label
    let date_range = if days.len() >= 2 {
        format!(
            "{} – {}",
            &days[0].date[5..],
            &days[days.len() - 1].date[5..]
        )
    } else if days.len() == 1 {
        days[0].date[5..].to_string()
    } else {
        String::new()
    };

    let chunks = Layout::vertical([
        Constraint::Length(1), // "messages" sparkline
        Constraint::Length(1), // label row
        Constraint::Length(1), // "sessions" sparkline
        Constraint::Length(1), // label row
        Constraint::Fill(1),   // date range
    ])
    .split(inner);

    // Messages sparkline
    let msg_sparkline = Sparkline::default()
        .data(&msg_data)
        .style(Style::default().fg(Color::Cyan));
    frame.render_widget(msg_sparkline, chunks[0]);

    let msg_label = Paragraph::new(Line::from(vec![
        Span::styled("msgs ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("(max {})", msg_data.iter().max().copied().unwrap_or(0)),
            Style::default().fg(Color::DarkGray),
        ),
    ]));
    frame.render_widget(msg_label, chunks[1]);

    // Sessions sparkline
    let sess_sparkline = Sparkline::default()
        .data(&sess_data)
        .style(Style::default().fg(Color::Magenta));
    frame.render_widget(sess_sparkline, chunks[2]);

    let sess_label = Paragraph::new(Line::from(vec![
        Span::styled("sessions ", Style::default().fg(Color::DarkGray)),
        Span::styled(
            format!("(max {})", sess_data.iter().max().copied().unwrap_or(0)),
            Style::default().fg(Color::DarkGray),
        ),
    ]));
    frame.render_widget(sess_label, chunks[3]);

    // Date range at bottom
    let date_para = Paragraph::new(date_range).style(Style::default().fg(Color::DarkGray));
    frame.render_widget(date_para, chunks[4]);
}
