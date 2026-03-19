use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Wrap},
    Frame,
};

use crate::app::App;
use crate::data::sessions::SessionStatus;
use crate::utils::format::truncate;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let Some(session) = app.selected_session() else {
        let block = Block::default()
            .title(" Session Detail ")
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Blue));
        let inner = block.inner(area);
        frame.render_widget(block, area);
        frame.render_widget(
            Paragraph::new("No sessions found").style(Style::default().fg(Color::DarkGray)),
            inner,
        );
        return;
    };

    let border_color = match session.status {
        SessionStatus::WaitingForInput => Color::Yellow,
        SessionStatus::Working => Color::Green,
        SessionStatus::Paused => Color::Blue,
        SessionStatus::Unknown => Color::Blue,
    };

    let block = Block::default()
        .title(" Session Detail ")
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut lines: Vec<Line> = vec![];

    // Session label (title)
    lines.push(Line::from(Span::styled(
        truncate(&session.label, inner.width as usize),
        Style::default()
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )));

    // Status
    let (status_icon, status_color) = match session.status {
        SessionStatus::WaitingForInput => ("? waiting for input", Color::Yellow),
        SessionStatus::Paused => ("⏸ paused", Color::Blue),
        SessionStatus::Working => ("⚙ working…", Color::Green),
        SessionStatus::Unknown => ("  —", Color::DarkGray),
    };
    lines.push(Line::from(Span::styled(
        status_icon,
        Style::default().fg(status_color),
    )));

    // Profile
    {
        let profile_label = if session.profile.is_empty() {
            "default"
        } else {
            &session.profile
        };
        let profile_color = match profile_label {
            "roku" => Color::Magenta,
            "personal" => Color::Red,
            "blend" => Color::LightBlue,
            _ => Color::Gray,
        };
        lines.push(Line::from(vec![
            Span::styled("Profile: ", Style::default().fg(Color::DarkGray)),
            Span::styled(profile_label.to_string(), Style::default().fg(profile_color)),
        ]));
    }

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

    // Context usage
    if let Some(pct) = session.context_percent {
        let color = if pct > 80.0 {
            Color::Red
        } else if pct > 50.0 {
            Color::Yellow
        } else {
            Color::Green
        };
        lines.push(Line::from(vec![
            Span::styled("Context: ", Style::default().fg(Color::DarkGray)),
            Span::styled(format!("{:.1}%", pct), Style::default().fg(color)),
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
