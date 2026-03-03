use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::app::App;
use crate::utils::format::truncate;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let block = Block::default()
        .title(" Session Detail ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let Some(session) = app.selected_session() else {
        let empty = Paragraph::new("No sessions found").style(Style::default().fg(Color::DarkGray));
        frame.render_widget(empty, inner);
        return;
    };

    let mut lines: Vec<Line> = vec![];

    // Session label (title)
    lines.push(Line::from(Span::styled(
        truncate(&session.label, inner.width as usize),
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));

    // PID
    if let Some(pid) = session.pid {
        lines.push(Line::from(vec![
            Span::styled("PID: ", Style::default().fg(Color::DarkGray)),
            Span::raw(pid.to_string()),
        ]));
    }

    // Session ID (truncated)
    if let Some(ref sid) = session.session_id {
        lines.push(Line::from(vec![
            Span::styled("Session: ", Style::default().fg(Color::DarkGray)),
            Span::raw(truncate(sid, 16)),
        ]));
    }

    lines.push(Line::from(""));

    // Current task
    if let Some(task) = app.current_task() {
        let display = task.active_form.as_deref().unwrap_or(&task.subject);
        lines.push(Line::from(vec![
            Span::styled("Current: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                truncate(display, inner.width.saturating_sub(10) as usize),
                Style::default().fg(Color::Yellow),
            ),
        ]));
        lines.push(Line::from(""));
    }

    // Task list
    if !app.tasks.is_empty() {
        lines.push(Line::from(Span::styled(
            "─── Tasks ───",
            Style::default().fg(Color::DarkGray),
        )));

        for task in &app.tasks {
            let icon = task.status_icon();
            let (icon_style, text_style) = match task.status.as_str() {
                "completed" => (
                    Style::default().fg(Color::Green),
                    Style::default().fg(Color::DarkGray),
                ),
                "in_progress" => (
                    Style::default().fg(Color::Yellow),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                _ => (Style::default().fg(Color::DarkGray), Style::default()),
            };

            let max_subj = inner.width.saturating_sub(4) as usize;
            lines.push(Line::from(vec![
                Span::styled(format!("{} ", icon), icon_style),
                Span::styled(truncate(&task.subject, max_subj), text_style),
            ]));
        }
    }

    let para = Paragraph::new(lines).wrap(Wrap { trim: true });
    frame.render_widget(para, inner);
}
