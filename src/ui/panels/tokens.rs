use ratatui::{
    layout::Rect,
    style::{Color, Style},
    widgets::{Bar, BarChart, BarGroup, Block, Borders},
    Frame,
};

use crate::app::App;
use crate::data::stats::{total_cache_read, total_input_tokens, total_output_tokens};
use crate::utils::format::format_tokens;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let input = total_input_tokens(&app.stats);
    let output = total_output_tokens(&app.stats);
    let cache = total_cache_read(&app.stats);

    let input_label = format!("In {}", format_tokens(input));
    let output_label = format!("Out {}", format_tokens(output));
    let cache_label = format!("Cache {}", format_tokens(cache));

    // Scale to thousands for display
    let input_k = input / 1000;
    let output_k = output / 1000;
    // Cache is very large (millions), show in millions (scale to K relative)
    let cache_scaled = cache / 1_000_000; // show as M units in K scale

    let bars = BarGroup::default().label("Tokens".into()).bars(&[
        Bar::default()
            .value(input_k)
            .label(input_label.as_str().into())
            .style(Style::default().fg(Color::Cyan)),
        Bar::default()
            .value(output_k)
            .label(output_label.as_str().into())
            .style(Style::default().fg(Color::Yellow)),
        Bar::default()
            .value(cache_scaled)
            .label(cache_label.as_str().into())
            .style(Style::default().fg(Color::Magenta)),
    ]);

    let chart = BarChart::default()
        .block(
            Block::default()
                .title(" Tokens ")
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Blue)),
        )
        .bar_width(6)
        .bar_gap(1)
        .data(bars)
        .direction(ratatui::layout::Direction::Horizontal);

    frame.render_widget(chart, area);
}
