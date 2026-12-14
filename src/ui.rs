use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Alignment},
    style::{Color, Style},
    widgets::{Block, BorderType, Borders, Paragraph},
    Terminal,
};
use std::io::Stdout;

pub type AppTerminal = Terminal<CrosstermBackend<Stdout>>;

pub fn viewport_size(terminal: &AppTerminal) -> std::io::Result<(u16, u16)> {
    let area = terminal.size()?;
    // Subtract 3 header + 1 footer + 2 top-bottom = 6 height
    // Also, Subtract 2 columns left - right = 2 width
    Ok((area.width.saturating_sub(2), area.height.saturating_sub(6)))
}

// Call this instead of printing in vid n img
pub fn render_frame(
    terminal: &mut AppTerminal,
    title: &str,
    framebuffer: &str,
    status: &str,
) -> std::io::Result<()> {
    terminal.draw(|frame| {
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([
                Constraint::Length(3), // header
                Constraint::Min(0),    // main ASCII view
                Constraint::Length(1), // bottom bar
            ])
            .split(frame.area());

        let header = Paragraph::new(format!(" termideo │ {}", title)).block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(Color::Magenta)),
        );

        let viewport = Paragraph::new(framebuffer)
            .alignment(Alignment::Center)
            .block(
                Block::default()
                    .title(" Playback ")
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(Color::Cyan)),
            );

        let footer: Paragraph<'_> = Paragraph::new(status).style(Style::default().fg(Color::DarkGray));

        frame.render_widget(header, chunks[0]);
        frame.render_widget(viewport, chunks[1]);
        frame.render_widget(footer, chunks[2]);
    })?;
    Ok(())
}