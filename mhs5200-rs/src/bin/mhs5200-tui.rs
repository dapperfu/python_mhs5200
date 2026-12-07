use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use mhs5200::{
    BABY_SHARK, Generator, NOTES, SerialTransport, Settings, TWINKLE, Waveform, apply_snapshot,
    note_frequency, parse_notes,
};
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

#[derive(Parser)]
#[command(about = "Live MHS-5200 panel. Optional --config loads a snapshot, then stays open.")]
struct Args {
    /// Serial device. Overrides the port inside --config.
    #[arg(long)]
    port: Option<String>,
    /// Snapshot to load before the panel opens. Sequence steps are ignored.
    #[arg(long)]
    config: Option<PathBuf>,
}

struct ChannelView {
    wave: Waveform,
    frequency_hz: f64,
    amplitude_v: f64,
    offset_v: f64,
    phase_deg: i64,
    duty_percent: f64,
}

struct Music {
    notes: Vec<String>,
    index: usize,
    in_gap: bool,
    next: Instant,
}

struct App {
    output_on: bool,
    channels: [ChannelView; 2],
    slot: u8,
    focus: usize,
    status: String,
    music: Option<Music>,
}

const FIELD_COUNT: usize = 14;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("mhs5200-tui: {err}");
            ExitCode::from(1)
        }
    }
}

fn run() -> Result<(), mhs5200::Error> {
    let args = Args::parse();
    let settings = args
        .config
        .as_ref()
        .map(|path| Settings::from_path(path))
        .transpose()?;
    let port = args
        .port
        .or_else(|| settings.as_ref().map(|cfg| cfg.device.port.clone()))
        .unwrap_or_else(|| "/dev/ttyUSB0".to_string());
    let mut generator = Generator::new(SerialTransport::open(&port)?);
    if let Some(settings) = settings.as_ref() {
        apply_snapshot(&mut generator, settings)?;
    }
    let mut app = App::read(&mut generator)?;
    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, &mut generator, &mut app);
    ratatui::restore();
    result
}

fn event_loop<T: mhs5200::Transport>(
    terminal: &mut ratatui::DefaultTerminal,
    generator: &mut Generator<T>,
    app: &mut App,
) -> Result<(), mhs5200::Error> {
    loop {
        step_music(generator, app)?;
        terminal.draw(|frame| draw(frame, app)).ok();
        let timeout = music_timeout(app);
        if event::poll(timeout).map_err(mhs5200::Error::from)?
            && let Event::Key(key) = event::read().map_err(mhs5200::Error::from)?
            && handle_key(generator, app, key)?
        {
            break;
        }
    }
    Ok(())
}

impl App {
    fn read<T: mhs5200::Transport>(generator: &mut Generator<T>) -> Result<Self, mhs5200::Error> {
        Ok(Self {
            output_on: generator.output_enabled()?,
            channels: [
                ChannelView::read(generator, 1)?,
                ChannelView::read(generator, 2)?,
            ],
            slot: 0,
            focus: 0,
            status: "connected".to_string(),
            music: None,
        })
    }
}

impl ChannelView {
    fn read<T: mhs5200::Transport>(
        generator: &mut Generator<T>,
        channel: u8,
    ) -> Result<Self, mhs5200::Error> {
        Ok(Self {
            wave: generator.wave(channel)?,
            frequency_hz: generator.frequency(channel)?,
            amplitude_v: generator.amplitude(channel)?,
            offset_v: generator.offset(channel)?,
            phase_deg: generator.phase(channel)?,
            duty_percent: generator.duty(channel)?,
        })
    }
}

fn music_timeout(app: &App) -> Duration {
    match &app.music {
        Some(music) => music.next.saturating_duration_since(Instant::now()),
        None => Duration::from_millis(200),
    }
}

fn step_music<T: mhs5200::Transport>(
    generator: &mut Generator<T>,
    app: &mut App,
) -> Result<(), mhs5200::Error> {
    let Some(music) = app.music.as_ref() else {
        return Ok(());
    };
    if Instant::now() < music.next {
        return Ok(());
    }
    let in_gap = music.in_gap;
    let index = music.index;
    let done = index >= music.notes.len();
    let note = music.notes.get(index).cloned();
    if in_gap {
        if done {
            generator.off()?;
            app.output_on = false;
            app.music = None;
            app.status = "song finished".to_string();
            return Ok(());
        }
        generator.set_amplitude(1, 0.0)?;
        app.channels[0].amplitude_v = 0.0;
        if let Some(music) = app.music.as_mut() {
            music.in_gap = false;
            music.next = Instant::now() + Duration::from_millis(100);
        }
        return Ok(());
    }
    let Some(note) = note else {
        app.music = None;
        return Ok(());
    };
    let hz = note_frequency(&note, 0)?;
    generator.set_frequency(1, hz)?;
    generator.set_amplitude(1, 1.0)?;
    generator.set_offset(1, 0.0)?;
    generator.set_wave(1, Waveform::Sine)?;
    app.channels[0].frequency_hz = hz;
    app.channels[0].amplitude_v = 1.0;
    app.channels[0].offset_v = 0.0;
    app.channels[0].wave = Waveform::Sine;
    app.status = format!("playing {note}");
    if let Some(music) = app.music.as_mut() {
        music.index += 1;
        music.in_gap = true;
        music.next = Instant::now() + Duration::from_millis(200);
    }
    Ok(())
}

fn start_song(app: &mut App, song: &str, name: &str) -> Result<(), mhs5200::Error> {
    let notes = parse_notes(song)?;
    app.music = Some(Music {
        notes,
        index: 0,
        in_gap: true,
        next: Instant::now(),
    });
    app.status = format!("playing {name}");
    Ok(())
}

fn handle_key<T: mhs5200::Transport>(
    generator: &mut Generator<T>,
    app: &mut App,
    key: KeyEvent,
) -> Result<bool, mhs5200::Error> {
    if key.kind != crossterm::event::KeyEventKind::Press {
        return Ok(false);
    }
    match key.code {
        KeyCode::Char('q') => return Ok(true),
        KeyCode::Esc => {
            generator.set_amplitude(1, 0.0)?;
            app.channels[0].amplitude_v = 0.0;
            app.music = None;
            app.status = "music stopped".to_string();
        }
        KeyCode::F(1) => {
            generator.on()?;
            app.output_on = true;
            start_song(app, TWINKLE, "twinkle")?;
        }
        KeyCode::F(2) => {
            generator.on()?;
            app.output_on = true;
            start_song(app, BABY_SHARK, "baby shark")?;
        }
        KeyCode::F(3) => {
            generator.on()?;
            app.output_on = true;
            start_song(app, &NOTES.concat(), "scale")?;
        }
        KeyCode::Up => app.focus = (app.focus + FIELD_COUNT - 1) % FIELD_COUNT,
        KeyCode::Down | KeyCode::Tab => app.focus = (app.focus + 1) % FIELD_COUNT,
        KeyCode::BackTab => app.focus = (app.focus + FIELD_COUNT - 1) % FIELD_COUNT,
        KeyCode::Left => adjust(generator, app, -1, key.modifiers)?,
        KeyCode::Right => adjust(generator, app, 1, key.modifiers)?,
        KeyCode::Char('s') => {
            generator.save(app.slot)?;
            app.status = format!("saved slot {}", app.slot);
        }
        KeyCode::Char('l') => {
            let slot = app.slot;
            generator.load(slot)?;
            *app = App::read(generator)?;
            app.slot = slot;
            app.status = format!("loaded slot {slot}");
        }
        KeyCode::Char('o') => toggle_output(generator, app)?,
        _ => {}
    }
    Ok(false)
}

fn toggle_output<T: mhs5200::Transport>(
    generator: &mut Generator<T>,
    app: &mut App,
) -> Result<(), mhs5200::Error> {
    if app.output_on {
        generator.off()?;
        app.output_on = false;
        app.status = "output off".to_string();
    } else {
        generator.on()?;
        app.output_on = true;
        app.status = "output on".to_string();
    }
    Ok(())
}

fn adjust<T: mhs5200::Transport>(
    generator: &mut Generator<T>,
    app: &mut App,
    sign: i64,
    modifiers: KeyModifiers,
) -> Result<(), mhs5200::Error> {
    let coarse = if modifiers.contains(KeyModifiers::CONTROL) {
        2
    } else if modifiers.contains(KeyModifiers::SHIFT) {
        1
    } else {
        0
    };
    match app.focus {
        0 => toggle_output(generator, app)?,
        1 => {
            let next = app.slot as i64 + sign;
            app.slot = next.rem_euclid(10) as u8;
            app.status = format!("memory slot {}", app.slot);
        }
        focus => {
            let channel_index = if focus < 8 { 0 } else { 1 };
            let field = if focus < 8 { focus - 2 } else { focus - 8 };
            let channel = (channel_index as u8) + 1;
            edit_field(generator, app, channel_index, channel, field, sign, coarse)?;
        }
    }
    Ok(())
}

fn edit_field<T: mhs5200::Transport>(
    generator: &mut Generator<T>,
    app: &mut App,
    channel_index: usize,
    channel: u8,
    field: usize,
    sign: i64,
    coarse: u8,
) -> Result<(), mhs5200::Error> {
    let view = &mut app.channels[channel_index];
    match field {
        0 => {
            view.wave = view.wave.cycle(sign > 0);
            generator.set_wave(channel, view.wave)?;
            app.status = format!("ch{channel} wave {}", view.wave.label());
        }
        1 => {
            let step = [1.0, 10.0, 100.0][coarse as usize];
            view.frequency_hz = (view.frequency_hz + step * sign as f64).max(0.0);
            generator.set_frequency(channel, view.frequency_hz)?;
            app.status = format!("ch{channel} {:.2} Hz", view.frequency_hz);
        }
        2 => {
            let step = [0.01, 0.1, 1.0][coarse as usize];
            view.amplitude_v = (view.amplitude_v + step * sign as f64).max(0.0);
            generator.set_amplitude(channel, view.amplitude_v)?;
            app.status = format!("ch{channel} {:.2} V", view.amplitude_v);
        }
        3 => {
            let step = [0.01, 0.1, 1.0][coarse as usize];
            view.offset_v += step * sign as f64;
            generator.set_offset(channel, view.offset_v)?;
            app.status = format!("ch{channel} offset {:.2} V", view.offset_v);
        }
        4 => {
            let step = [1, 10, 45][coarse as usize];
            view.phase_deg = (view.phase_deg + step * sign).rem_euclid(360);
            generator.set_phase(channel, view.phase_deg)?;
            app.status = format!("ch{channel} phase {} deg", view.phase_deg);
        }
        _ => {
            let step = [1.0, 5.0, 10.0][coarse as usize];
            view.duty_percent = (view.duty_percent + step * sign as f64).clamp(0.0, 100.0);
            generator.set_duty(channel, view.duty_percent)?;
            app.status = format!("ch{channel} duty {:.1}%", view.duty_percent);
        }
    }
    Ok(())
}

fn draw(frame: &mut Frame, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Length(8),
            Constraint::Length(8),
            Constraint::Min(4),
        ])
        .split(frame.area());
    let output = if app.output_on { "ON" } else { "OFF" };
    let header = Paragraph::new(Line::from(vec![
        styled(0, app, format!(" output {output} ")),
        Span::raw("  "),
        styled(1, app, format!(" memory slot {} ", app.slot)),
        Span::raw("  "),
        Span::raw(app.status.clone()),
    ]))
    .block(Block::default().title("MHS-5200").borders(Borders::ALL));
    frame.render_widget(header, chunks[0]);
    frame.render_widget(channel_paragraph(app, 0), chunks[1]);
    frame.render_widget(channel_paragraph(app, 1), chunks[2]);
    let help = Paragraph::new(vec![
        Line::from("Up/Down move   Left/Right adjust   Shift/Ctrl coarser   o output"),
        Line::from("s save slot    l load slot         F1 twinkle  F2 baby shark  F3 scale"),
        Line::from("Esc stop music    q quit"),
    ])
    .block(Block::default().title("keys").borders(Borders::ALL));
    frame.render_widget(help, chunks[3]);
}

fn channel_paragraph(app: &App, index: usize) -> Paragraph<'static> {
    let channel = &app.channels[index];
    let base = 2 + index * 6;
    let lines = vec![
        Line::from(styled(
            base,
            app,
            format!(" wave {} ", channel.wave.label()),
        )),
        Line::from(styled(
            base + 1,
            app,
            format!(" frequency {:.2} Hz ", channel.frequency_hz),
        )),
        Line::from(styled(
            base + 2,
            app,
            format!(" amplitude {:.2} V ", channel.amplitude_v),
        )),
        Line::from(styled(
            base + 3,
            app,
            format!(" offset {:.2} V ", channel.offset_v),
        )),
        Line::from(styled(
            base + 4,
            app,
            format!(" phase {} deg ", channel.phase_deg),
        )),
        Line::from(styled(
            base + 5,
            app,
            format!(" duty {:.1}% ", channel.duty_percent),
        )),
    ];
    Paragraph::new(lines).block(
        Block::default()
            .title(format!("channel {}", index + 1))
            .borders(Borders::ALL),
    )
}

fn styled(focus: usize, app: &App, text: String) -> Span<'static> {
    let style = if app.focus == focus {
        Style::default()
            .fg(Color::Black)
            .bg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default()
    };
    Span::styled(text, style)
}
