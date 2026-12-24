use super::{Result, effects::Effects, interactive};
use crossterm::{
    event::{self, Event, KeyCode as Key, KeyEventKind, KeyModifiers},
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::Rect,
    style::Stylize,
    text::Line,
    widgets::{Paragraph, Wrap},
};
use std::{
    io::{self, Write},
    time::{Duration, Instant},
};

type Screen = Terminal<CrosstermBackend<io::Stdout>>;
pub struct Ui {
    screen: Option<Screen>,
    pub title: String,
    pub effects: Option<Effects>,
}
impl Drop for Ui {
    fn drop(&mut self) {
        if self.screen.is_some() {
            let _ = execute!(io::stdout(), LeaveAlternateScreen, crossterm::cursor::Show);
            let _ = terminal::disable_raw_mode();
        }
    }
}
#[derive(Debug)]
pub struct Cancel;
impl std::fmt::Display for Cancel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("中断")
    }
}
impl std::error::Error for Cancel {}
fn quit() -> Box<dyn std::error::Error> {
    io::Error::from(io::ErrorKind::Interrupted).into()
}
fn key(wait: Duration) -> Result<Option<Key>> {
    if event::poll(wait)?
        && let Event::Key(k) = event::read()?
        && k.kind != KeyEventKind::Release
    {
        if k.code == Key::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
            return Err(Box::new(Cancel));
        }
        return Ok(Some(k.code));
    }
    Ok(None)
}
impl Ui {
    pub fn new() -> Result<Self> {
        let mut ui = Self {
            screen: None,
            title: String::new(),
            effects: None,
        };
        if interactive() {
            ui.screen = Some(Terminal::new(CrosstermBackend::new(io::stdout()))?);
            terminal::enable_raw_mode()?;
            execute!(io::stdout(), EnterAlternateScreen)?;
            ui.screen.as_mut().unwrap().clear()?;
        }
        Ok(ui)
    }
    pub fn expired(&self) -> bool {
        self.effects
            .as_ref()
            .and_then(Effects::deadline)
            .is_some_and(|d| Instant::now() >= d)
    }
    fn draw(&mut self, body: &str, input: &str, help: &str, scroll: u16) -> Result<()> {
        let Some(term) = &mut self.screen else {
            return Ok(());
        };
        let title = self.title.as_str();
        term.draw(|f| {
            let area = f.area();
            let w = area.width.min(74);
            let h = area.height.min(24);
            let x = (area.width - w) / 2;
            let row = |y, height| Rect::new(x, (area.height - h) / 2 + y, w, height);
            if h < 6 || w < 20 {
                f.render_widget(Paragraph::new("端末を広げてください"), area);
                return;
            }
            if let Some(fx) = &self.effects {
                fx.render(f, row(0, h), title, body, input);
                return;
            }
            f.render_widget(Paragraph::new(title.cyan().bold()).centered(), row(1, 1));
            let room = h - 5;
            let top = 2 + room.saturating_sub(body.lines().count() as u16 + 2) / 2;
            f.render_widget(
                Paragraph::new(body)
                    .bold()
                    .centered()
                    .wrap(Wrap { trim: false })
                    .scroll((scroll, 0)),
                row(top, h - 3 - top),
            );
            f.render_widget(
                Paragraph::new(input.yellow().bold()).centered(),
                row(
                    if body.lines().count() == 1 && !input.is_empty() {
                        (top + 3).min(h - 3)
                    } else {
                        h - 3
                    },
                    1,
                ),
            );
            f.render_widget(Paragraph::new(help.dark_gray()).centered(), row(h - 1, 1));
        })?;
        Ok(())
    }
    pub fn choose(&mut self, options: &[(&str, &str)]) -> Result<String> {
        let lookup = |typed: &str| {
            options
                .iter()
                .enumerate()
                .position(|(i, (cmd, _))| typed == *cmd || (i >= 3 && typed == (i - 2).to_string()))
        };
        let mut selected = 0usize;
        let mut typed = String::new();
        let labels: Vec<String> = options
            .iter()
            .enumerate()
            .map(|(i, (cmd, title))| {
                let n = if i < 3 {
                    cmd.to_string()
                } else {
                    (i - 2).to_string()
                };
                format!("{n:>3}   {title}")
            })
            .collect();
        loop {
            if self.screen.is_none() {
                typed = self.ask(&labels.join("\n"))?;
            } else {
                let visible = (terminal::size()?.1.saturating_sub(6) as usize).clamp(1, 11);
                let first = selected
                    .saturating_sub(visible / 2)
                    .min(options.len().saturating_sub(visible));
                let body = labels
                    .iter()
                    .enumerate()
                    .skip(first)
                    .take(visible)
                    .map(|(i, s)| {
                        if i == selected {
                            format!("▶  {s}  ◀")
                        } else {
                            s.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
                self.draw(
                    &body,
                    &format!("{typed}   {} / {}", selected + 1, options.len()),
                    "↑ ↓ 選択   Enter 開始   Esc 終了",
                    0,
                )?;
                let pressed = key(Duration::from_secs(60))?;
                match pressed {
                    Some(Key::Up) => {
                        selected = (selected + options.len() - 1) % options.len();
                        typed.clear()
                    }
                    Some(Key::Down) => {
                        selected = (selected + 1) % options.len();
                        typed.clear()
                    }
                    Some(Key::Esc) => return Err(quit()),
                    Some(Key::Char(c)) if c.is_ascii_alphanumeric() => typed.push(c),
                    Some(Key::Backspace) => {
                        typed.pop();
                    }
                    Some(Key::Enter) if typed.is_empty() => {
                        return Ok(options[selected].0.to_owned());
                    }
                    Some(Key::Enter) => {
                        if typed == "q" {
                            return Err(quit());
                        }
                    }
                    _ => continue,
                }
                if pressed == Some(Key::Enter) {
                    if let Some(idx) = lookup(&typed) {
                        return Ok(options[idx].0.to_owned());
                    }
                    typed.clear();
                }
                if typed.is_empty() {
                    continue;
                }
                if let Some(idx) = lookup(&typed) {
                    selected = idx
                }
                continue;
            }
            if let Some(idx) = lookup(&typed) {
                return Ok(options[idx].0.to_owned());
            }
        }
    }
    pub fn flash(&mut self, text: &str, ms: u64) -> Result<()> {
        if self.screen.is_none() {
            println!("{text}");
            return Ok(());
        }
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            self.draw(text, "", "Esc  終了", 0)?;
            if matches!(
                key(end.saturating_duration_since(Instant::now()))?,
                Some(Key::Esc | Key::Char('q'))
            ) {
                return Err(quit());
            }
        }
        Ok(())
    }
    pub fn page(&mut self, body: &str) -> Result<()> {
        if self.screen.is_none() {
            println!("{body}");
            return Ok(());
        }
        let mut scroll = 0;
        loop {
            self.draw(body, "", "↑↓ 移動  Enter 閉じる", scroll)?;
            match key(Duration::from_secs(60))? {
                Some(Key::Enter) => return Ok(()),
                Some(Key::Esc | Key::Char('q')) => return Err(quit()),
                Some(Key::Down) if scroll + 1 < body.lines().count() as u16 => scroll += 1,
                Some(Key::Up) => scroll = scroll.saturating_sub(1),
                _ => {}
            }
        }
    }
    pub fn input(&mut self, body: &str, numeric: bool, empty: bool) -> Result<Option<String>> {
        if self.screen.is_none() {
            println!("{body}");
            loop {
                print!("> ");
                io::stdout().flush()?;
                let mut s = String::new();
                if io::stdin().read_line(&mut s)? == 0 || s.trim() == "q" {
                    return Err(quit());
                }
                let s = s.trim();
                if (empty || !s.is_empty()) && (!numeric || s.bytes().all(|b| b.is_ascii_digit())) {
                    return Ok(Some(s.into()));
                }
            }
        }
        let mut s = String::new();
        let mut scroll = 0;
        loop {
            if self.expired() {
                return Ok(None);
            }
            let width = terminal::size()?.0.min(74).saturating_sub(6) as usize;
            let mut tail = &s[s
                .char_indices()
                .rev()
                .nth(width)
                .map_or(0, |(i, c)| i + c.len_utf8())..];
            while Line::from(tail).width() > width {
                tail = &tail[tail.chars().next().unwrap().len_utf8()..]
            }
            let hint = if empty {
                "Enter  続ける    Esc  終了"
            } else {
                "Enter  決定    Esc  終了"
            };
            self.draw(body, &format!("{tail}▏"), hint, scroll)?;
            let mut wait = self.effects.as_ref().and_then(Effects::deadline).map_or(
                Duration::from_secs(60),
                |d| {
                    d.saturating_duration_since(Instant::now())
                        .min(Duration::from_millis(100))
                },
            );
            if self.effects.as_ref().is_some_and(Effects::animating) {
                wait = wait.min(Duration::from_millis(42));
            }
            let k = key(wait)?;
            if self.expired() {
                return Ok(None);
            }
            if matches!(k, Some(Key::Char('m' | 'M')))
                && let Some(fx) = &mut self.effects
            {
                fx.toggle();
                continue;
            }
            match k {
                Some(Key::Esc) => return Err(quit()),
                Some(Key::Char('q')) if numeric || empty => return Err(quit()),
                Some(Key::Enter) if s.trim() == "q" => return Err(quit()),
                Some(Key::Enter) if empty || !s.trim().is_empty() => {
                    return Ok(Some(s.trim().to_owned()));
                }
                Some(Key::Char(c))
                    if !empty && (!numeric || c.is_ascii_digit()) && !c.is_control() =>
                {
                    s.push(c)
                }
                Some(Key::Backspace) => {
                    s.pop();
                }
                Some(Key::Down) if scroll + 1 < body.lines().count() as u16 => scroll += 1,
                Some(Key::Up) => scroll = scroll.saturating_sub(1),
                _ => {}
            }
        }
    }
    pub fn ask(&mut self, body: &str) -> Result<String> {
        self.input(body, false, false)?.ok_or_else(quit)
    }
}
