use std::{error::Error, io, time::Duration};

use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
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
const FINGER_COLORS: [Color; 4] = [Color::Red, Color::Green, Color::Yellow, Color::Blue];
const STRING_INFO: [(&str, char, u8); 4] = [
    ("Mi", 'E', 76),
    ("La", 'A', 69),
    ("Re", 'D', 62),
    ("Sol", 'G', 55),
];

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
    should_quit: bool,
}

impl Default for App {
    fn default() -> Self {
        Self {
            key_index: 5,
            position_index: 1,
            mode: Mode::Major,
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

    while !app.should_quit {
        terminal.draw(|frame| render(frame, &app))?;
        if event::poll(Duration::from_millis(250))? {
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
        KeyCode::Char('q') | KeyCode::Esc => app.should_quit = true,
        _ => {}
    }
}

fn render(frame: &mut Frame, app: &App) {
    let areas = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(8),
            Constraint::Length(7),
            Constraint::Length(3),
        ])
        .split(frame.area());

    render_header(frame, areas[0], app);
    render_fretboard(frame, areas[1], app);
    render_details(frame, areas[2], app);
    render_footer(frame, areas[3]);
}

fn render_header(frame: &mut Frame, area: Rect, app: &App) {
    let key = app.key();
    let tonic = app.mode.tonic(key);
    let relative = match app.mode {
        Mode::Major => key.minor,
        Mode::Minor => key.major,
    };
    let line = Line::from(vec![
        Span::styled("Tonalidad: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(format!("{tonic} {}  ", app.mode.name())),
        Span::styled("Relativa: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(format!(
            "{} {}  ",
            relative,
            if matches!(app.mode, Mode::Major) {
                "menor"
            } else {
                "mayor"
            }
        )),
        Span::styled("Armadura: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(format!("{}  ", key.accidentals())),
        Span::styled("Posición: ", Style::default().add_modifier(Modifier::BOLD)),
        Span::raw(format!("{}  ", app.position_name())),
        Span::styled(
            format!("Tónica: {tonic}"),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
    ]);

    frame.render_widget(
        Paragraph::new(line).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Rosin · Diapasón de violín "),
        ),
        area,
    );
}

fn render_fretboard(frame: &mut Frame, area: Rect, app: &App) {
    let key = app.key();
    let tonic_pitch_class = tonic_pitch_class(app.mode.tonic(key));
    let mut lines = vec![render_axis()];

    for (string_name, open_letter, open_midi) in STRING_INFO {
        let placements = finger_placements(key, app.position_index, open_letter, open_midi);
        let avoid_open = key.alteration(open_letter) != 0;
        let mut spans = vec![Span::styled(
            format!("{string_name:<5}│"),
            Style::default().fg(Color::Cyan),
        )];

        for semitone in 0..=16 {
            if semitone == 0 {
                let pitch = natural_pitch_class(open_letter);
                let style = if avoid_open {
                    Style::default().fg(Color::DarkGray)
                } else {
                    Style::default().fg(Color::White)
                };
                let style = tonic_style(style, pitch == tonic_pitch_class);
                spans.push(Span::styled(centered_cell(&open_letter.to_string()), style));
            } else if let Some(placement) = placements
                .iter()
                .find(|placement| placement.semitone == semitone)
            {
                let style = tonic_style(
                    Style::default().fg(FINGER_COLORS[placement.finger - 1]),
                    placement.pitch_class == tonic_pitch_class,
                );
                spans.push(Span::styled(centered_cell(&placement.note_name), style));
            } else {
                spans.push(Span::styled("────", Style::default().fg(Color::DarkGray)));
            }
        }
        lines.push(Line::from(spans));
    }

    frame.render_widget(
        Paragraph::new(lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Diapasón · semitonos desde la cuerda al aire (0–16) "),
        ),
        area,
    );
}

fn render_axis() -> Line<'static> {
    let mut spans = vec![Span::styled(
        "st   │",
        Style::default()
            .fg(Color::DarkGray)
            .add_modifier(Modifier::BOLD),
    )];
    for semitone in 0..=16 {
        spans.push(Span::styled(
            format!("{semitone:^4}"),
            Style::default()
                .fg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        ));
    }
    Line::from(spans)
}

fn render_details(frame: &mut Frame, area: Rect, app: &App) {
    let sections = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(43), Constraint::Percentage(57)])
        .split(area);

    let legend = vec![
        Line::from(Span::styled(
            "1 Índice",
            Style::default().fg(FINGER_COLORS[0]),
        )),
        Line::from(Span::styled(
            "2 Medio",
            Style::default().fg(FINGER_COLORS[1]),
        )),
        Line::from(Span::styled(
            "3 Anular",
            Style::default().fg(FINGER_COLORS[2]),
        )),
        Line::from(Span::styled(
            "4 Meñique",
            Style::default().fg(FINGER_COLORS[3]),
        )),
        Line::from(vec![
            Span::styled("0 Al aire blanco", Style::default().fg(Color::White)),
            Span::raw(" / "),
            Span::styled("gris=evitar", Style::default().fg(Color::DarkGray)),
        ]),
    ];
    frame.render_widget(
        Paragraph::new(legend).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Dedos y colores "),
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
            Span::styled(format!("{string_name}: "), Style::default().fg(Color::Cyan)),
            Span::raw(summary),
        ]));
    }
    frame.render_widget(
        Paragraph::new(tight_lines).block(
            Block::default()
                .borders(Borders::ALL)
                .title(" Dedos pegados (semitono) "),
        ),
        sections[1],
    );
}

fn render_footer(frame: &mut Frame, area: Rect) {
    let line = Line::from(vec![
        Span::styled("←/→, h/l", Style::default().fg(Color::Yellow)),
        Span::raw(" tonalidad  "),
        Span::styled("↑/↓, k/j", Style::default().fg(Color::Yellow)),
        Span::raw(" posición  "),
        Span::styled("m", Style::default().fg(Color::Yellow)),
        Span::raw(" alternar Mayor/Menor  "),
        Span::styled("q/Esc", Style::default().fg(Color::Yellow)),
        Span::raw(" salir"),
    ]);
    frame.render_widget(
        Paragraph::new(line).block(Block::default().borders(Borders::ALL)),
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
        style.add_modifier(Modifier::BOLD | Modifier::UNDERLINED)
    } else {
        style
    }
}

fn centered_cell(text: &str) -> String {
    format!("{text:^4}")
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
