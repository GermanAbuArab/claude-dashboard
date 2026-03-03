use ratatui::{
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Gauge, Paragraph},
    Frame,
};

use crate::app::App;
use crate::utils::format::{format_percent, format_tokens};

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Context ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    match &app.context {
        None => {
            let na = Paragraph::new(Line::from(Span::styled(
                "N/A",
                Style::default().fg(Color::DarkGray),
            )));
            frame.render_widget(na, inner);
        }
        Some(ctx) => {
            let chunks = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .split(inner);

            // Ratio gauge
            let gauge_color = if ctx.ratio > 0.8 {
                Color::Red
            } else if ctx.ratio > 0.6 {
                Color::Yellow
            } else {
                Color::Green
            };

            let gauge = Gauge::default()
                .gauge_style(Style::default().fg(gauge_color).bg(Color::DarkGray))
                .ratio(ctx.ratio);
            frame.render_widget(gauge, chunks[0]);

            // Percentage label
            let pct =
                Paragraph::new(format_percent(ctx.ratio)).style(Style::default().fg(gauge_color));
            frame.render_widget(pct, chunks[1]);

            // Token counts
            let detail = Paragraph::new(format!(
                "{}/{}",
                format_tokens(ctx.used),
                format_tokens(ctx.total)
            ))
            .style(Style::default().fg(Color::DarkGray));
            frame.render_widget(detail, chunks[2]);
        }
    }
}
