use ratatui::{
    buffer::Buffer,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Widget},
};

use crate::app::App;
impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([
                Constraint::Min(30),    // board
                Constraint::Length(26), // sidebar
            ])
            .split(area);

        self.render_board(chunks[0], buf);
        self.render_sidebar(chunks[1], buf);
    }
}
impl App {
    fn render_board(&self, area: Rect, buf: &mut Buffer) {
        let cols = 12;
        let rows = 8;

        let mut lines = Vec::with_capacity(rows);

        for y in 0..rows {
            let mut spans = Vec::with_capacity(cols);

            for x in 0..cols {
                let idx = y * cols + x;
                let tile = self.board.grid[idx];

                let is_cursor = self.cursor.y == y && self.cursor.x == x;
                let is_visible = self.visible_tiles.0 == Some(idx)
                    || self.visible_tiles.1 == Some(idx)
                    || tile.is_none();

                let content = match (tile, is_visible) {
                    (Some(c), true) => format!(" {} ", c),
                    (Some(_), false) => " ■ ".to_string(),
                    (None, _) => "   ".to_string(),
                };

                let mut style = Style::default();

                if tile.is_none() {
                    style = style.fg(Color::DarkGray);
                }

                if is_cursor {
                    style = style
                        .bg(Color::White)
                        .fg(Color::Black)
                        .add_modifier(Modifier::BOLD);
                }

                spans.push(Span::styled(content, style));
            }

            lines.push(Line::from(spans));
        }

        let board = Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title(" Board "))
            .alignment(Alignment::Center);

        board.render(area, buf);
    }
    fn render_sidebar(&self, area: Rect, buf: &mut Buffer) {
        let mut lines: Vec<Line> = Vec::new();

        for player in &self.players {
            let is_current = player.current_up;

            let name_style = if is_current {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let indicator = if is_current { "▶ " } else { "  " };

            lines.push(Line::from(vec![
                Span::styled(indicator, name_style),
                Span::styled(&player.name, name_style),
            ]));

            lines.push(Line::from(Span::styled(
                format!("  Matches: {}", player.matches),
                Style::default().fg(Color::Green),
            )));

            lines.push(Line::from("")); // spacing
        }

        let sidebar = Paragraph::new(lines)
            .block(Block::default().borders(Borders::ALL).title(" Players "))
            .alignment(Alignment::Left);

        sidebar.render(area, buf);
    }
}
