use std::{
    error::Error,
    io,
    time::{Duration, Instant},
};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
};

const KEY_SIGNATURES: [KeySignature; 11] = [
    KeySignature {
        major: "Db",
        minor: "Bb",
        accidental_count: -5,
    },
    KeySignature {
        major: "Ab",
        minor: "F",
        accidental_count: -4,
    },
    KeySignature {
        major: "Eb",
        minor: "C",
        accidental_count: -3,
    },
    KeySignature {
        major: "Bb",
        minor: "G",
        accidental_count: -2,
    },
    KeySignature {
        major: "F",
        minor: "D",
        accidental_count: -1,
    },
    KeySignature {
        major: "C",
        minor: "A",
        accidental_count: 0,
    },
    KeySignature {
        major: "G",
        minor: "E",
        accidental_count: 1,
    },
    KeySignature {
        major: "D",
        minor: "B",
        accidental_count: 2,
    },
    KeySignature {
        major: "A",
        minor: "F#",
        accidental_count: 3,
    },
    KeySignature {
        major: "E",
        minor: "C#",
        accidental_count: 4,
    },
    KeySignature {
        major: "B",
        minor: "G#",
        accidental_count: 5,
    },
];

const FLAT_ORDER: [char; 7] = ['B', 'E', 'A', 'D', 'G', 'C', 'F'];
const SHARP_ORDER: [char; 7] = ['F', 'C', 'G', 'D', 'A', 'E', 'B'];
const LETTERS: [char; 7] = ['C', 'D', 'E', 'F', 'G', 'A', 'B'];
const NATURAL_PITCH_CLASSES: [i8; 7] = [0, 2, 4, 5, 7, 9, 11];
const NATURAL_STEPS: [i8; 7] = [2, 2, 1, 2, 2, 2, 1];
const SHARP_NOTE_NAMES: [&str; 12] = [
    "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
];
const FLAT_NOTE_NAMES: [&str; 12] = [
    "C", "Db", "D", "Eb", "E", "F", "Gb", "G", "Ab", "A", "Bb", "B",
];
const GRUVBOX_BG0: Color = Color::Rgb(40, 40, 40);
const GRUVBOX_BG1: Color = Color::Rgb(60, 56, 54);
const GRUVBOX_BG2: Color = Color::Rgb(80, 73, 69);
const GRUVBOX_FG: Color = Color::Rgb(235, 219, 178);
const GRUVBOX_FG0: Color = Color::Rgb(251, 241, 199);
const GRUVBOX_MUTED: Color = Color::Rgb(124, 111, 100);
const GRUVBOX_GRAY: Color = Color::Rgb(146, 131, 116);
const GRUVBOX_RED: Color = Color::Rgb(251, 73, 52);
const GRUVBOX_GREEN: Color = Color::Rgb(184, 187, 38);
const GRUVBOX_YELLOW: Color = Color::Rgb(250, 189, 47);
const GRUVBOX_BLUE: Color = Color::Rgb(131, 165, 152);
const GRUVBOX_PURPLE: Color = Color::Rgb(211, 134, 155);
const GRUVBOX_AQUA: Color = Color::Rgb(142, 192, 124);
const GRUVBOX_ORANGE: Color = Color::Rgb(254, 128, 25);
const FINGER_COLORS: [Color; 4] = [GRUVBOX_RED, GRUVBOX_GREEN, GRUVBOX_YELLOW, GRUVBOX_BLUE];
const STRING_INFO: [(&str, char, u8); 4] = [
    ("Mi", 'E', 76),
    ("La", 'A', 69),
    ("Re", 'D', 62),
    ("Sol", 'G', 55),
];
const HEADER_HEIGHT: u16 = 4;
const BOARD_MIN_HEIGHT: u16 = 10;
const BOARD_MAX_HEIGHT: u16 = 12;
const DETAILS_HEIGHT: u16 = 6;
const FOOTER_HEIGHT: u16 = 3;
const MIN_CONTENT_WIDTH: u16 = 76;
const MAX_CONTENT_WIDTH: u16 = 134;
const MIN_CONTENT_HEIGHT: u16 = HEADER_HEIGHT + BOARD_MIN_HEIGHT + DETAILS_HEIGHT + FOOTER_HEIGHT;
const MAX_CONTENT_HEIGHT: u16 = 30;
const MAX_UI_HEIGHT: u16 = HEADER_HEIGHT + BOARD_MAX_HEIGHT + DETAILS_HEIGHT + FOOTER_HEIGHT;

#[derive(Clone, Copy)]
struct KeySignature {
    major: &'static str,
    minor: &'static str,
    accidental_count: i8,
}

impl KeySignature {
    fn alteration(self, letter: char) -> i8 {
        if self.accidental_count < 0 {
            let flat_count = usize::from(self.accidental_count.unsigned_abs());
            if FLAT_ORDER[..flat_count].contains(&letter) {
                -1
            } else {
                0
            }
        } else {
            let sharp_count = self.accidental_count as usize;
            if SHARP_ORDER[..sharp_count].contains(&letter) {
                1
            } else {
                0
            }
        }
    }

    fn accidentals(self) -> String {
        if self.accidental_count == 0 {
            return "ninguna".to_owned();
        }

        let (order, accidental, count) = if self.accidental_count < 0 {
            (
                &FLAT_ORDER,
                'b',
                self.accidental_count.unsigned_abs() as usize,
            )
        } else {
            (&SHARP_ORDER, '#', self.accidental_count as usize)
        };

        order[..count]
            .iter()
            .map(|letter| format!("{letter}{accidental}"))
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Clone, Copy)]
enum Mode {
    Major,
    Minor,
}

impl Mode {
    fn toggle(&mut self) {
        *self = match self {
            Self::Major => Self::Minor,
            Self::Minor => Self::Major,
        };
    }

    fn name(self) -> &'static str {
        match self {
            Self::Major => "Mayor",
            Self::Minor => "Menor",
        }
    }

    fn tonic(self, key: KeySignature) -> &'static str {
        match self {
            Self::Major => key.major,
            Self::Minor => key.minor,
        }
    }
}

struct App {
    key_index: usize,
    position_index: usize,
    mode: Mode,
    show_chromatic_notes: bool,
    should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            key_index: 5,
            position_index: 1,
            mode: Mode::Major,
            show_chromatic_notes: false,
            should_quit: false,
        }
    }
}

impl App {
    fn key(&self) -> KeySignature {
        KEY_SIGNATURES[self.key_index]
    }

    fn move_key(&mut self, offset: isize) {
        self.key_index =
            (self.key_index as isize + offset).rem_euclid(KEY_SIGNATURES.len() as isize) as usize;
    }

    fn move_position(&mut self, offset: isize) {
        self.position_index = (self.position_index as isize + offset).clamp(0, 5) as usize;
    }

    fn position_name(&self) -> &'static str {
        match self.position_index {
            0 => "Media posición",
            1 => "1.ª posición",
            2 => "2.ª posición",
            3 => "3.ª posición",
            4 => "4.ª posición",
            _ => "5.ª posición",
        }
    }
}

struct TerminalSession {
    restored: bool,
}

impl TerminalSession {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        if let Err(error) = execute!(io::stdout(), EnterAlternateScreen) {
            let _ = disable_raw_mode();
            return Err(error);
        }
        Ok(Self { restored: false })
    }

    fn restore(&mut self) -> io::Result<()> {
        disable_raw_mode()?;
        execute!(io::stdout(), LeaveAlternateScreen)?;
        self.restored = true;
        Ok(())
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        if !self.restored {
            let _ = disable_raw_mode();
            let _ = execute!(io::stdout(), LeaveAlternateScreen);
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut session = TerminalSession::enter()?;
    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let result = run_app(&mut terminal);
    terminal.show_cursor()?;
    session.restore()?;
    result?;
    Ok(())
}

fn run_app(terminal: &mut Terminal<CrosstermBackend<io::Stdout>>) -> io::Result<()> {
    let mut app = App::default();
    let animation_start = Instant::now();

    while !app.should_quit {
        let time = animation_start.elapsed().as_secs_f64();
        terminal.draw(|frame| render(frame, &app, time))?;
        if event::poll(Duration::from_millis(60))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    handle_key(&mut app, key.code);
                }
            }
        }
    }

    Ok(())
}

fn handle_key(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Left | KeyCode::Char('h') => app.move_key(-1),
        KeyCode::Right | KeyCode::Char('l') => app.move_key(1),
        KeyCode::Up | KeyCode::Char('k') => app.move_position(1),
        KeyCode::Down | KeyCode::Char('j') => app.move_position(-1),
        KeyCode::Char('m') => app.mode.toggle(),
        KeyCode::Char('n') => app.show_chromatic_notes = !app.show_chromatic_notes,
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        _ => {}
    }
}

fn render(frame: &mut Frame, app: &App, time: f64) {
    let screen = frame.area();
    render_ascii_bg(frame, screen, time);

    if screen.width < MIN_CONTENT_WIDTH || screen.height < MIN_CONTENT_HEIGHT {
        render_small_notice(frame, screen);
        return;
    }

    let content_area = centered_rect(
        screen,
        screen.width.min(MAX_CONTENT_WIDTH),
        screen.height.min(MAX_CONTENT_HEIGHT),
    );
    let ui_area = centered_rect(
        content_area,
        content_area.width,
        content_area.height.min(MAX_UI_HEIGHT),
    );
    frame.render_widget(Clear, ui_area);

    let board_height = ui_area
        .height
        .saturating_sub(HEADER_HEIGHT + DETAILS_HEIGHT + FOOTER_HEIGHT)
        .clamp(BOARD_MIN_HEIGHT, BOARD_MAX_HEIGHT);
    let areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(HEADER_HEIGHT),
            Constraint::Length(board_height),
            Constraint::Length(DETAILS_HEIGHT),
            Constraint::Length(FOOTER_HEIGHT),
        ])
        .split(ui_area);

    render_header(frame, areas[0], app);
    render_fretboard(frame, areas[1], app);
    render_details(frame, areas[2], app);
    render_footer(frame, areas[3]);
}

fn centered_rect(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width);
    let height = height.min(area.height);
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

fn center_lines(mut lines: Vec<Line<'static>>, height: u16) -> Vec<Line<'static>> {
    let spare = usize::from(height).saturating_sub(lines.len());
    let top_padding = spare / 2;
    let bottom_padding = spare - top_padding;
    let mut centered = Vec::with_capacity(lines.len() + spare);
    centered.extend((0..top_padding).map(|_| Line::default()));
    centered.append(&mut lines);
    centered.extend((0..bottom_padding).map(|_| Line::default()));
    centered
}

fn render_ascii_bg(frame: &mut Frame, area: Rect, time: f64) {
    const RAMP: &[char] = &[' ', '.', '-', '+', 'o', 'x', 'X'];
    let buffer = frame.buffer_mut();

    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            let nx = f64::from(x) * 0.09;
            let ny = f64::from(y) * 0.18;

            let v1 = (nx + time * 0.4).sin() * (ny - time * 0.2).cos();
            let v2 = ((nx * 1.7 - ny * 1.3) + time * 0.3).sin() * 0.5;
            let v3 = ((nx * 0.6 + ny * 2.1) - time * 0.25).cos() * 0.5;
            let value = ((v1 + v2 + v3 + 2.0) / 4.0).clamp(0.0, 1.0);
            let intensity = if value < 0.38 {
                0.0
            } else {
                (value - 0.38) / 0.62
            };
            let index = (intensity * (RAMP.len() - 1) as f64).round() as usize;
            let red = (intensity * 95.0) as u8;
            let green = (intensity * 70.0) as u8;
            let blue = (intensity * 50.0) as u8;

            if let Some(cell) = buffer.cell_mut((x, y)) {
                cell.set_char(RAMP[index]);
                cell.set_fg(Color::Rgb(red, green, blue));
                cell.set_bg(GRUVBOX_BG0);
            }
        }
    }
}

fn render_small_notice(frame: &mut Frame, area: Rect) {
    let notice_area = centered_rect(area, area.width.min(52), area.height.min(5));
    frame.render_widget(Clear, notice_area);
    let lines = if area.width >= 42 && area.height >= 5 {
        vec![
            Line::from(Span::styled(
                "Terminal demasiado pequeña",
                Style::default()
                    .fg(GRUVBOX_YELLOW)
                    .add_modifier(Modifier::BOLD),
            )),
            Line::from(Span::styled(
                format!("Se requiere al menos {MIN_CONTENT_WIDTH} × {MIN_CONTENT_HEIGHT}"),
                Style::default().fg(GRUVBOX_FG),
            )),
        ]
    } else {
        vec![Line::from(Span::styled(
            "Amplía la terminal",
            Style::default()
                .fg(GRUVBOX_YELLOW)
                .add_modifier(Modifier::BOLD),
        ))]
    };
    frame.render_widget(
        Paragraph::new(center_lines(lines, notice_area.height.saturating_sub(2)))
            .alignment(Alignment::Center)
            .style(Style::default().bg(GRUVBOX_BG1))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .style(Style::default().bg(GRUVBOX_BG1))
                    .border_style(Style::default().fg(GRUVBOX_ORANGE))
                    .title(" Rosin ")
                    .title_alignment(Alignment::Center),
            ),
        notice_area,
    );
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let key = app.key();
    let tonic = app.mode.tonic(key);
    let relative = match app.mode {
        Mode::Major => key.minor,
        Mode::Minor => key.major,
    };
    let relative_mode = if matches!(app.mode, Mode::Major) {
        "menor"
    } else {
        "mayor"
    };
    let lines = vec![
        Line::from(vec![
            Span::styled(
                "Tonalidad: ",
                Style::default()
                    .fg(GRUVBOX_AQUA)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{tonic} {}  ", app.mode.name()),
                Style::default()
                    .fg(GRUVBOX_PURPLE)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::styled("Relativa: ", Style::default().fg(GRUVBOX_AQUA)),
            Span::styled(
                format!("{relative} {relative_mode}  "),
                Style::default().fg(GRUVBOX_GREEN),
            ),
            Span::styled("Posición: ", Style::default().fg(GRUVBOX_AQUA)),
            Span::styled(
                app.position_name(),
                Style::default()
                    .fg(GRUVBOX_YELLOW)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("Armadura: ", Style::default().fg(GRUVBOX_AQUA)),
            Span::styled(
                format!("{}  ", key.accidentals()),
                Style::default()
                    .fg(GRUVBOX_ORANGE)
                    .add_modifier(Modifier::ITALIC),
            ),
            Span::styled("Tónica resaltada: ", Style::default().fg(GRUVBOX_AQUA)),
            Span::styled(
                tonic,
                Style::default()
                    .fg(GRUVBOX_FG0)
                    .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            ),
            Span::raw("  "),
            Span::styled("Cromáticas: ", Style::default().fg(GRUVBOX_AQUA)),
            Span::styled(
                if app.show_chromatic_notes {
                    "visibles"
                } else {
                    "ocultas"
                },
                Style::default()
                    .fg(GRUVBOX_ORANGE)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
    ];

    frame.render_widget(
        Paragraph::new(center_lines(lines, area.height.saturating_sub(2)))
            .alignment(Alignment::Center)
            .style(Style::default().bg(GRUVBOX_BG1))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .style(Style::default().bg(GRUVBOX_BG1))
                    .border_style(Style::default().fg(GRUVBOX_AQUA))
                    .title(" Rosin · Diapasón de violín ")
                    .title_alignment(Alignment::Center),
            ),
        area,
    );
}

fn render_fretboard(frame: &mut Frame, area: Rect, app: &App) {
    if area.width >= 100 {
        let sections = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(18), Constraint::Min(0)])
            .split(area);
        render_key_staff(frame, sections[0], app.key());
        render_board(frame, sections[1], app);
    } else {
        let sections = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(3), Constraint::Min(7)])
            .split(area);
        render_compact_key_art(frame, sections[0], app.key());
        render_board(frame, sections[1], app);
    }
}

fn render_key_staff(frame: &mut Frame, area: Rect, key: KeySignature) {
    let title = format!(" {} · armadura ", key.major);
    let block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default().bg(GRUVBOX_BG1))
        .border_style(Style::default().fg(GRUVBOX_PURPLE))
        .title(title)
        .title_alignment(Alignment::Center);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let width = inner.width as usize;
    let height = inner.height.min(9) as usize;
    let mut rows = vec![vec![' '; width]; height];
    for line_index in 0..5 {
        let row = line_index * (height - 1) / 4;
        rows[row].fill('─');
    }

    for (index, (letter, accidental)) in key_accidentals(key).into_iter().enumerate() {
        let x = 1 + index * 3;
        if x >= width {
            break;
        }
        let row = staff_row(letter, accidental) * (height - 1) / 8;
        rows[row][x] = if accidental < 0 { 'b' } else { '#' };
    }

    let lines = rows
        .into_iter()
        .map(|row| {
            Line::from(
                row.into_iter()
                    .map(|symbol| {
                        let style = match symbol {
                            '#' => Style::default()
                                .fg(GRUVBOX_YELLOW)
                                .add_modifier(Modifier::BOLD),
                            'b' => Style::default()
                                .fg(GRUVBOX_PURPLE)
                                .add_modifier(Modifier::BOLD),
                            _ => Style::default().fg(GRUVBOX_BG2),
                        };
                        Span::styled(symbol.to_string(), style)
                    })
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Vec<_>>();
    frame.render_widget(
        Paragraph::new(center_lines(lines, inner.height))
            .alignment(Alignment::Center)
            .style(Style::default().bg(GRUVBOX_BG1)),
        inner,
    );
}

fn render_compact_key_art(frame: &mut Frame, area: Rect, key: KeySignature) {
    let mut spans = vec![Span::styled(
        "Pentagrama: ",
        Style::default()
            .fg(GRUVBOX_AQUA)
            .add_modifier(Modifier::BOLD),
    )];
    let accidentals = key_accidentals(key);
    if accidentals.is_empty() {
        spans.push(Span::styled(
            "──── ♮ ────  sin alteraciones",
            Style::default().fg(GRUVBOX_GRAY),
        ));
    } else {
        spans.push(Span::styled("── ", Style::default().fg(GRUVBOX_BG2)));
        for (_, accidental) in accidentals {
            spans.push(Span::styled(
                if accidental < 0 { "b" } else { "#" },
                Style::default()
                    .fg(if accidental < 0 {
                        GRUVBOX_PURPLE
                    } else {
                        GRUVBOX_YELLOW
                    })
                    .add_modifier(Modifier::BOLD),
            ));
            spans.push(Span::styled(" ─ ", Style::default().fg(GRUVBOX_BG2)));
        }
        spans.push(Span::styled(
            format!("{} mayor", key.major),
            Style::default()
                .fg(GRUVBOX_FG0)
                .add_modifier(Modifier::BOLD),
        ));
    }

    frame.render_widget(
        Paragraph::new(Line::from(spans))
            .alignment(Alignment::Center)
            .style(Style::default().bg(GRUVBOX_BG1))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .style(Style::default().bg(GRUVBOX_BG1))
                    .border_style(Style::default().fg(GRUVBOX_PURPLE))
                    .title(" Armadura ASCII ")
                    .title_alignment(Alignment::Center),
            ),
        area,
    );
}

fn staff_row(letter: char, accidental: i8) -> usize {
    match (letter, accidental) {
        ('F', 1) | ('F', -1) => 0,
        ('G', 1) => 1,
        ('E', -1) => 1,
        ('D', 1) | ('D', -1) => 2,
        ('C', 1) => 3,
        ('B', -1) => 4,
        ('A', 1) | ('A', -1) => 5,
        ('G', -1) => 6,
        _ => 0,
    }
}

fn key_accidentals(key: KeySignature) -> Vec<(char, i8)> {
    if key.accidental_count < 0 {
        FLAT_ORDER[..key.accidental_count.unsigned_abs() as usize]
            .iter()
            .map(|letter| (*letter, -1))
            .collect()
    } else {
        SHARP_ORDER[..key.accidental_count as usize]
            .iter()
            .map(|letter| (*letter, 1))
            .collect()
    }
}

fn render_board(frame: &mut Frame, area: Rect, app: &App) {
    let key = app.key();
    let tonic_pitch_class = tonic_pitch_class(app.mode.tonic(key));
    let placements = STRING_INFO
        .iter()
        .map(|(_, open_letter, open_midi)| {
            finger_placements(key, app.position_index, *open_letter, *open_midi)
        })
        .collect::<Vec<_>>();

    let notes = STRING_INFO
        .iter()
        .zip(&placements)
        .map(|((_, open_letter, open_midi), string_placements)| {
            (0..=16)
                .map(|semitone| {
                    let placement = string_placements
                        .iter()
                        .find(|placement| usize::from(placement.semitone) == semitone);
                    displayed_note_name(
                        *open_letter,
                        *open_midi,
                        semitone,
                        key,
                        placement,
                        app.show_chromatic_notes,
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let label_widths = (0..=16)
        .map(|semitone| {
            notes
                .iter()
                .map(|row| row[semitone].chars().count())
                .chain(std::iter::once(semitone.to_string().len()))
                .max()
                .unwrap_or(1)
        })
        .collect::<Vec<_>>();
    let total_label_width: usize = label_widths.iter().sum();
    let available_width = usize::from(area.width.saturating_sub(2));
    let prefix_width = 6;
    let separator_width = if total_label_width + 16 * 2 + prefix_width <= available_width {
        2
    } else if total_label_width + 16 + prefix_width <= available_width {
        1
    } else {
        0
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .style(Style::default().bg(GRUVBOX_BG1))
        .border_style(Style::default().fg(GRUVBOX_AQUA))
        .title(" Diapasón · semitonos 0–16 · notas de cada cuerda ")
        .title_alignment(Alignment::Center);
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let mut axis = vec![Span::styled(
        "st   │",
        Style::default()
            .fg(GRUVBOX_AQUA)
            .add_modifier(Modifier::BOLD),
    )];
    for semitone in 0..=16 {
        axis.push(Span::styled(
            centered_cell(&semitone.to_string(), label_widths[semitone]),
            Style::default().fg(GRUVBOX_FG).add_modifier(Modifier::BOLD),
        ));
        if semitone < 16 && separator_width > 0 {
            axis.push(Span::styled(
                "-".to_owned(),
                Style::default().fg(GRUVBOX_BG2),
            ));
            if separator_width == 2 {
                axis.push(Span::raw(" "));
            }
        }
    }
    let mut lines = vec![Line::from(axis)];

    for (row_index, (string_name, open_letter, _)) in STRING_INFO.iter().enumerate() {
        let avoid_open = key.alteration(*open_letter) != 0;
        let mut spans = vec![Span::styled(
            format!("{string_name:<5}│"),
            Style::default()
                .fg(GRUVBOX_AQUA)
                .add_modifier(Modifier::BOLD),
        )];

        for semitone in 0..=16 {
            let placement = placements[row_index]
                .iter()
                .find(|placement| usize::from(placement.semitone) == semitone);
            let pitch = if semitone == 0 {
                natural_pitch_class(*open_letter)
            } else if let Some(placement) = placement {
                placement.pitch_class
            } else {
                note_pitch_class(STRING_INFO[row_index].2, semitone)
            };
            let style = if semitone == 0 {
                if avoid_open {
                    Style::default().fg(GRUVBOX_MUTED)
                } else {
                    Style::default().fg(GRUVBOX_FG0)
                }
            } else if let Some(placement) = placement {
                Style::default()
                    .fg(FINGER_COLORS[placement.finger - 1])
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(GRUVBOX_MUTED)
            };
            let style = tonic_style(style, pitch == tonic_pitch_class);
            spans.push(Span::styled(
                centered_cell(&notes[row_index][semitone], label_widths[semitone]),
                style,
            ));
            if semitone < 16 && separator_width > 0 {
                if notes[row_index][semitone] == "-" {
                    spans.push(Span::raw(" ".repeat(separator_width)));
                } else {
                    spans.push(Span::styled(
                        "-".to_owned(),
                        Style::default().fg(GRUVBOX_BG2),
                    ));
                    if separator_width == 2 {
                        spans.push(Span::raw(" "));
                    }
                }
            }
        }
        lines.push(Line::from(spans));
    }

    frame.render_widget(
        Paragraph::new(center_lines(lines, inner.height))
            .alignment(Alignment::Center)
            .style(Style::default().bg(GRUVBOX_BG1)),
        inner,
    );
}

fn chromatic_note_name(open_midi: u8, semitone: usize, key: KeySignature) -> String {
    let pitch_class = note_pitch_class(open_midi, semitone) as usize;
    let names = if key.accidental_count < 0 {
        &FLAT_NOTE_NAMES
    } else {
        &SHARP_NOTE_NAMES
    };
    names[pitch_class].to_owned()
}

fn displayed_note_name(
    open_letter: char,
    open_midi: u8,
    semitone: usize,
    key: KeySignature,
    placement: Option<&FingerPlacement>,
    show_chromatic_notes: bool,
) -> String {
    let pitch_class = note_pitch_class(open_midi, semitone);
    if semitone == 0 {
        if !show_chromatic_notes && key.alteration(open_letter) != 0 && !is_in_key(pitch_class, key)
        {
            "-".to_owned()
        } else {
            open_letter.to_string()
        }
    } else if let Some(placement) = placement {
        placement.note_name.clone()
    } else if !show_chromatic_notes && !is_in_key(pitch_class, key) {
        "-".to_owned()
    } else {
        chromatic_note_name(open_midi, semitone, key)
    }
}

fn note_pitch_class(open_midi: u8, semitone: usize) -> i8 {
    ((usize::from(open_midi % 12) + semitone) % 12) as i8
}

fn is_in_key(pitch_class: i8, key: KeySignature) -> bool {
    const MAJOR_SCALE_INTERVALS: [i8; 7] = [0, 2, 4, 5, 7, 9, 11];
    let tonic = tonic_pitch_class(key.major);
    MAJOR_SCALE_INTERVALS
        .iter()
        .any(|interval| (tonic + interval).rem_euclid(12) == pitch_class.rem_euclid(12))
}

fn render_details(frame: &mut Frame, area: Rect, app: &App) {
    let sections = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(area);

    let legend = vec![
        Line::from(vec![
            Span::styled("1 Índice: rojo  ", Style::default().fg(FINGER_COLORS[0])),
            Span::styled("2 Medio: verde", Style::default().fg(FINGER_COLORS[1])),
        ]),
        Line::from(vec![
            Span::styled(
                "3 Anular: amarillo  ",
                Style::default().fg(FINGER_COLORS[2]),
            ),
            Span::styled("4 Meñique: azul", Style::default().fg(FINGER_COLORS[3])),
        ]),
        Line::from(vec![
            Span::styled("0 Aire: blanco / ", Style::default().fg(GRUVBOX_FG0)),
            Span::styled("gris oscuro = evitar", Style::default().fg(GRUVBOX_MUTED)),
        ]),
        Line::from(Span::styled(
            "Tónica: negrita + subrayado",
            Style::default()
                .fg(GRUVBOX_AQUA)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
        )),
    ];
    frame.render_widget(
        Paragraph::new(legend)
            .alignment(Alignment::Center)
            .style(Style::default().bg(GRUVBOX_BG1))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .style(Style::default().bg(GRUVBOX_BG1))
                    .border_style(Style::default().fg(GRUVBOX_PURPLE))
                    .title(" Dedos y colores ")
                    .title_alignment(Alignment::Center),
            ),
        sections[0],
    );

    let key = app.key();
    let mut tight_lines = vec![];
    for (string_name, open_letter, open_midi) in STRING_INFO {
        let placements = finger_placements(key, app.position_index, open_letter, open_midi);
        let pairs = close_fingers(&placements);
        let summary = if pairs.is_empty() {
            "ninguno".to_owned()
        } else {
            pairs.join(", ")
        };
        tight_lines.push(Line::from(vec![
            Span::styled(
                format!("{string_name}: "),
                Style::default().fg(GRUVBOX_AQUA),
            ),
            Span::styled(summary, Style::default().fg(GRUVBOX_FG)),
        ]));
    }
    frame.render_widget(
        Paragraph::new(center_lines(
            tight_lines,
            sections[1].height.saturating_sub(2),
        ))
        .alignment(Alignment::Center)
        .style(Style::default().bg(GRUVBOX_BG1))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .style(Style::default().bg(GRUVBOX_BG1))
                .border_style(Style::default().fg(GRUVBOX_GREEN))
                .title(" Dedos pegados (semitono) ")
                .title_alignment(Alignment::Center),
        ),
        sections[1],
    );
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let line = Line::from(vec![
        Span::styled("←/→ h/l", Style::default().fg(GRUVBOX_YELLOW)),
        Span::raw(" clave │ "),
        Span::styled("↑/↓ k/j", Style::default().fg(GRUVBOX_GREEN)),
        Span::raw(" posición │ "),
        Span::styled("m", Style::default().fg(GRUVBOX_PURPLE)),
        Span::raw(" modo │ "),
        Span::styled("n", Style::default().fg(GRUVBOX_ORANGE)),
        Span::raw(" cromáticas │ "),
        Span::styled("q/Esc", Style::default().fg(GRUVBOX_RED)),
        Span::raw(" salir"),
    ]);
    frame.render_widget(
        Paragraph::new(center_lines(vec![line], area.height.saturating_sub(2)))
            .alignment(Alignment::Center)
            .style(Style::default().bg(GRUVBOX_BG1))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .style(Style::default().bg(GRUVBOX_BG1))
                    .border_style(Style::default().fg(GRUVBOX_YELLOW))
                    .title_alignment(Alignment::Center),
            ),
        area,
    );
}

#[derive(Clone)]
struct FingerPlacement {
    finger: usize,
    semitone: u8,
    note_name: String,
    pitch_class: i8,
}

fn finger_placements(
    key: KeySignature,
    position_index: usize,
    open_letter: char,
    open_midi: u8,
) -> Vec<FingerPlacement> {
    (1..=4)
        .filter_map(|finger| {
            let degree = if position_index == 0 {
                finger
            } else {
                position_index + finger - 1
            };
            let letter = letter_at_degree(open_letter, degree);
            let natural_distance = natural_distance(degree, open_letter);
            let key_alteration = key.alteration(letter);
            let accidental = if position_index == 0 && finger == 1 {
                1 - natural_distance
            } else {
                key_alteration
            };
            let distance = natural_distance + accidental;

            if !(1..=16).contains(&distance) {
                return None;
            }

            let pitch_class =
                (i16::from(open_midi % 12) + i16::from(natural_distance) + i16::from(accidental))
                    .rem_euclid(12) as i8;

            Some(FingerPlacement {
                finger,
                semitone: distance as u8,
                note_name: spell_note(letter, accidental, key_alteration),
                pitch_class,
            })
        })
        .collect()
}

fn close_fingers(placements: &[FingerPlacement]) -> Vec<String> {
    let mut sorted = placements.to_vec();
    sorted.sort_by_key(|placement| placement.semitone);
    sorted
        .windows(2)
        .filter_map(|pair| {
            (pair[1].semitone - pair[0].semitone == 1)
                .then(|| format!("{}-{}", pair[0].finger, pair[1].finger))
        })
        .collect()
}

fn natural_distance(degree: usize, open_letter: char) -> i8 {
    let mut letter_index = letter_index(open_letter);
    let mut distance = 0;
    for _ in 0..degree {
        distance += NATURAL_STEPS[letter_index];
        letter_index = (letter_index + 1) % LETTERS.len();
    }
    distance
}

fn letter_at_degree(open_letter: char, degree: usize) -> char {
    LETTERS[(letter_index(open_letter) + degree) % LETTERS.len()]
}

fn letter_index(letter: char) -> usize {
    LETTERS
        .iter()
        .position(|candidate| *candidate == letter)
        .unwrap()
}

fn natural_pitch_class(letter: char) -> i8 {
    NATURAL_PITCH_CLASSES[letter_index(letter)]
}

fn spell_note(letter: char, accidental: i8, key_alteration: i8) -> String {
    if accidental == 0 && key_alteration != 0 {
        format!("{letter}♮")
    } else {
        format!("{letter}{}", accidental_suffix(accidental))
    }
}

fn accidental_suffix(accidental: i8) -> &'static str {
    match accidental {
        -1 => "b",
        1 => "#",
        _ => "",
    }
}

fn tonic_pitch_class(tonic: &str) -> i8 {
    let mut chars = tonic.chars();
    let letter = chars.next().unwrap();
    let accidental = match chars.next() {
        Some('b') => -1,
        Some('#') => 1,
        _ => 0,
    };
    (natural_pitch_class(letter) + accidental).rem_euclid(12)
}

fn tonic_style(style: Style, is_tonic: bool) -> Style {
    if is_tonic {
        style
            .bg(GRUVBOX_BG2)
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    } else {
        style
    }
}

fn centered_cell(text: &str, width: usize) -> String {
    let text_width = text.chars().count();
    if text_width >= width {
        return text.to_owned();
    }

    let left_padding = (width - text_width) / 2;
    let right_padding = width - text_width - left_padding;
    format!(
        "{}{text}{}",
        " ".repeat(left_padding),
        " ".repeat(right_padding)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::backend::TestBackend;

    fn buffer_text(backend: &TestBackend, width: u16, height: u16) -> String {
        let mut text = String::new();
        for y in 0..height {
            for x in 0..width {
                text.push_str(backend.buffer()[(x, y)].symbol());
            }
        }
        text
    }

    #[test]
    fn first_position_follows_the_key_signature() {
        let placements = finger_placements(KEY_SIGNATURES[6], 1, 'G', 55);
        assert_eq!(
            placements
                .iter()
                .map(|placement| placement.semitone)
                .collect::<Vec<_>>(),
            [2, 4, 5, 7]
        );
        assert_eq!(
            placements
                .iter()
                .map(|placement| placement.note_name.as_str())
                .collect::<Vec<_>>(),
            ["A", "B", "C", "D"]
        );
        assert_eq!(close_fingers(&placements), ["2-3"]);
    }

    #[test]
    fn half_position_starts_one_semitone_above_each_open_string() {
        for (_, open_letter, open_midi) in STRING_INFO {
            let placements = finger_placements(KEY_SIGNATURES[5], 0, open_letter, open_midi);
            assert_eq!(placements[0].semitone, 1);
        }
    }

    #[test]
    fn key_signature_alters_and_marks_open_strings() {
        let db_major = KEY_SIGNATURES[0];
        assert_eq!(db_major.accidentals(), "Bb Eb Ab Db Gb");
        assert!(
            STRING_INFO
                .iter()
                .all(|(_, letter, _)| db_major.alteration(*letter) != 0)
        );
        assert!(
            STRING_INFO
                .iter()
                .all(|(_, letter, _)| KEY_SIGNATURES[5].alteration(*letter) == 0)
        );
    }

    #[test]
    fn chromatic_toggle_hides_only_unplayed_notes_outside_the_key() {
        let c_major = KEY_SIGNATURES[5];
        let mut app = App::default();
        assert!(!app.show_chromatic_notes);
        handle_key(&mut app, KeyCode::Char('n'));
        assert!(app.show_chromatic_notes);

        assert_eq!(displayed_note_name('G', 55, 1, c_major, None, true), "G#");
        assert_eq!(displayed_note_name('G', 55, 1, c_major, None, false), "-");
        assert_eq!(displayed_note_name('G', 55, 2, c_major, None, false), "A");

        let half_position = finger_placements(c_major, 0, 'G', 55);
        assert_eq!(
            displayed_note_name('G', 55, 1, c_major, Some(&half_position[0]), false),
            "Ab"
        );
    }

    #[test]
    fn layout_centers_and_bounds_the_app_across_terminal_sizes() {
        assert_eq!(
            centered_rect(
                Rect::new(0, 0, 180, 60),
                MAX_CONTENT_WIDTH,
                MAX_CONTENT_HEIGHT
            ),
            Rect::new(23, 15, 134, 30)
        );

        for (width, height) in [(80, 24), (120, 25), (180, 60), (60, 18)] {
            let backend = TestBackend::new(width, height);
            let mut terminal = Terminal::new(backend).unwrap();
            terminal
                .draw(|frame| render(frame, &App::default(), 0.0))
                .unwrap();
        }
    }

    #[test]
    fn animated_ascii_background_stays_behind_opaque_panels() {
        let mut terminal = Terminal::new(TestBackend::new(160, 40)).unwrap();
        terminal
            .draw(|frame| render(frame, &App::default(), 0.0))
            .unwrap();

        let before = buffer_text(terminal.backend(), 160, 40);
        let occupied = centered_rect(Rect::new(0, 0, 160, 40), 134, 25);
        assert_eq!(
            terminal.backend().buffer()[(occupied.x + 1, occupied.y + 1)].symbol(),
            " "
        );
        assert!(matches!(
            terminal.backend().buffer()[(0, 0)].symbol(),
            "." | "-" | "+" | "o" | "x" | "X"
        ));

        terminal
            .draw(|frame| render(frame, &App::default(), 1.5))
            .unwrap();

        let after = buffer_text(terminal.backend(), 160, 40);
        assert_ne!(before, after);
    }
}
