use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn draw(frame: &mut Frame, area: Rect) {
    let now = chrono::Local::now();
    let time_str = now.format("%H:%M:%S %a %b %d").to_string();

    let inner_width = area.width.saturating_sub(2) as usize;
    let title_text = "Claude Dashboard";
    let padding = inner_width
        .saturating_sub(title_text.len())
        .saturating_sub(time_str.len())
        .saturating_sub(2);
    let spaces = " ".repeat(padding);

    let line = Line::from(vec![
        Span::styled(
            format!(" {}", title_text),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw(spaces),
        Span::styled(format!("{} ", time_str), Style::default().fg(Color::Yellow)),
    ]);

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Blue));

    let para = Paragraph::new(line).block(block);
    frame.render_widget(para, area);
}
