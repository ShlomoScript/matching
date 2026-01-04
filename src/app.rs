use std::time::{Duration, Instant};

use crate::{
    event::{AppEvent, Event, EventHandler},
    game::{Board, Player},
};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
};

#[derive(Debug, Clone, Default)]
pub struct Cursor {
    pub y: usize,
    pub x: usize,
}

#[derive(Debug, Clone)]
pub enum FlipState {
    Idle,
    Waiting {
        first: usize,
        second: usize,
        started_at: Instant,
    },
}

impl Cursor {
    pub fn index(&self) -> usize {
        self.y * 12 + self.x
    }
}
#[derive(Debug, Clone, Default)]
pub struct Idgen(u32);

impl Idgen {
    pub fn next(&mut self) -> u32 {
        let id = self.0;
        self.0 += 1;
        id
    }
}
/// Application.
#[derive(Debug)]
pub struct App {
    /// Is the application running?
    pub running: bool,
    pub board: Board,
    pub visible_tiles: (Option<usize>, Option<usize>),
    pub cursor: Cursor,
    pub players: Vec<Player>,
    pub current_player: u32,
    pub id_gen: Idgen,
    pub flip_state: FlipState,
    /// Event handler.
    pub events: EventHandler,
}

impl Default for App {
    fn default() -> Self {
        let mut id_gen = Idgen::default();
        Self {
            running: true,
            board: {
                let mut board = Board::new();
                board.shuffle();
                board
            },
            visible_tiles: (None, None),
            cursor: Cursor::default(),
            players: vec![
                {
                    let mut player = Player::new(id_gen.next(), "player_1".to_string());
                    player.current_up = true;
                    player
                },
                Player::new(id_gen.next(), "player_2".to_string()),
            ],
            current_player: 0,
            id_gen,
            flip_state: FlipState::Idle,
            events: EventHandler::new(),
        }
    }
}

impl App {
    /// Constructs a new instance of [`App`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Run the application's main loop.
    pub async fn run(mut self, mut terminal: DefaultTerminal) -> color_eyre::Result<()> {
        while self.running {
            terminal.draw(|frame| frame.render_widget(&self, frame.area()))?;
            match self.events.next().await? {
                Event::Tick => self.tick(),
                Event::Crossterm(event) => match event {
                    crossterm::event::Event::Key(key_event)
                        if key_event.kind == crossterm::event::KeyEventKind::Press =>
                    {
                        self.handle_key_events(key_event)?
                    }
                    _ => {}
                },
                Event::App(app_event) => match app_event {
                    AppEvent::HideMatch(c) => self.hide_match(c),
                    AppEvent::FlipCard(t) => self.flip_tile(t),
                    AppEvent::UnflipAll => self.visible_tiles = (None, None),
                    AppEvent::Quit => self.quit(),
                },
            }
        }
        Ok(())
    }

    /// Handles the key events and updates the state of [`App`].
    pub fn handle_key_events(&mut self, key_event: KeyEvent) -> color_eyre::Result<()> {
        match key_event.code {
            KeyCode::Up => self.move_cursor(-1, 0),
            KeyCode::Down => self.move_cursor(1, 0),
            KeyCode::Left => self.move_cursor(0, -1),
            KeyCode::Right => self.move_cursor(0, 1),

            KeyCode::Enter | KeyCode::Char(' ') => {
                let idx = self.cursor.index();
                self.events.send(AppEvent::FlipCard(idx));
            }
            KeyCode::Esc | KeyCode::Char('q') => self.events.send(AppEvent::Quit),
            KeyCode::Char('c' | 'C') if key_event.modifiers == KeyModifiers::CONTROL => {
                self.events.send(AppEvent::Quit)
            }
            // Other handlers you could add here.
            _ => {}
        }
        Ok(())
    }

    /// Handles the tick event of the terminal.
    ///
    /// The tick event is where you can update the state of your application with any logic that
    /// needs to be updated at a fixed frame rate. E.g. polling a server, updating an animation.
    pub fn tick(&mut self) {
        let FlipState::Waiting {
            first,
            second,
            started_at,
        } = &self.flip_state
        else {
            return;
        };

        if started_at.elapsed() < Duration::from_secs(2) {
            return;
        }

        let a = self.board.grid[*first];
        let b = self.board.grid[*second];

        if a.is_some() && a == b {
            // MATCH
            let c = a.unwrap();
            self.events.send(AppEvent::HideMatch(c));

            // increment score
            if let Some(p) = self.players.iter_mut().find(|p| p.current_up) {
                p.matches += 1;
            }
        } else {
            // NO MATCH → switch player
            self.next_player();
        }

        self.visible_tiles = (None, None);
        self.flip_state = FlipState::Idle;
    }

    /// Set running to false to quit the application.
    pub fn quit(&mut self) {
        self.running = false;
    }

    pub fn hide_match(&mut self, c: char) {
        for t in self.board.grid.iter_mut() {
            if *t == Some(c) {
                t.take();
            }
        }
    }
    fn is_tile_valid(&self, idx: usize) -> bool {
        self.board.grid[idx].is_some()
    }
    fn move_cursor(&mut self, dy: isize, dx: isize) {
        let mut y = self.cursor.y as isize;
        let mut x = self.cursor.x as isize;

        loop {
            y += dy;
            x += dx;

            if y < 0 || y >= 8 || x < 0 || x >= 12 {
                break;
            }

            let idx = (y as usize) * 12 + (x as usize);

            if self.is_tile_valid(idx) {
                self.cursor.y = y as usize;
                self.cursor.x = x as usize;
                break;
            }
        }
    }
    pub fn flip_tile(&mut self, tile: usize) {
        if !matches!(self.flip_state, FlipState::Idle) {
            return;
        }

        if self.board.grid[tile].is_none() {
            return;
        }

        match self.visible_tiles {
            (None, None) => {
                self.visible_tiles.0 = Some(tile);
            }
            (Some(first), None) if first != tile => {
                self.visible_tiles.1 = Some(tile);

                self.flip_state = FlipState::Waiting {
                    first,
                    second: tile,
                    started_at: Instant::now(),
                };
            }
            _ => {}
        }
    }
    fn next_player(&mut self) {
        let len = self.players.len();

        let current_idx = self.players.iter().position(|p| p.current_up).unwrap();

        self.players[current_idx].current_up = false;
        self.players[(current_idx + 1) % len].current_up = true;
    }
}
