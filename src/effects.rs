use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Stylize},
    text::Line,
    widgets::Paragraph,
};
use std::time::{Duration, Instant};

#[derive(Default)]
pub struct Effects {
    timer: Option<(Instant, Duration)>,
    last: Option<(Instant, bool)>,
    streak: usize,
    quiet: bool,
}

impl Effects {
    pub fn start(&mut self, seconds: Option<u64>) {
        self.timer = seconds.map(|s| {
            let length = Duration::from_secs(s);
            (Instant::now() + length, length)
        });
    }
    pub fn deadline(&self) -> Option<Instant> {
        self.timer.map(|t| t.0)
    }
    pub fn answer(&mut self, ok: bool) {
        self.streak = if ok { self.streak + 1 } else { 0 };
        self.last = Some((Instant::now(), ok));
    }
    pub fn toggle(&mut self) {
        self.quiet = !self.quiet
    }
    pub fn animating(&self) -> bool {
        !self.quiet
            && self
                .last
                .is_some_and(|(at, _)| at.elapsed() < Duration::from_millis(650))
    }
    pub fn render(&self, f: &mut Frame, area: Rect, title: &str, body: &str, input: &str) {
        let (w, h) = (area.width, area.height);
        let row = |y, height| Rect::new(area.x, area.y + y, w, height);
        let tall = h >= 17 && w >= 24;
        let center = if tall { h / 2 + 1 } else { h / 2 };
        let mut heading = title.to_owned();
        if let Some((end, length)) = self.timer {
            let left = end.saturating_duration_since(Instant::now());
            let s = left.as_secs_f64().ceil() as u64;
            let time = format!("{:02}:{:02}", s / 60, s % 60);
            let ratio = left.as_secs_f64() / length.as_secs_f64();
            let (clock, color) = clock(&time, ratio, if tall && !self.quiet { w } else { 0 });
            if tall {
                let height = clock.lines().count() as u16;
                f.render_widget(
                    Paragraph::new(clock).centered().bold().fg(color),
                    row(4 - height / 2, height),
                );
                let size = w.min(40) as usize;
                let n = (ratio * size as f64).ceil() as usize;
                let bar = Line::from(vec![
                    "━".repeat(n).fg(color),
                    "─".repeat(size - n).dark_gray(),
                ]);
                f.render_widget(Paragraph::new(bar).centered(), row(7, 1));
            } else {
                heading = format!("{time}  {title}");
            }
        }
        f.render_widget(Paragraph::new(heading).centered().cyan(), row(0, 1));
        f.render_widget(Paragraph::new(body).centered().bold(), row(center - 1, 1));
        f.render_widget(
            Paragraph::new(input).centered().yellow().bold(),
            row(center + 1, 1),
        );
        if let Some((at, ok)) = self.last {
            let ms = at.elapsed().as_millis();
            let label = if !ok {
                "MISS".into()
            } else if self.streak >= 2 {
                format!("{} COMBO", self.streak)
            } else {
                "GOOD".into()
            };
            let color = if !ok {
                Color::LightRed
            } else if self.streak >= 5 {
                Color::Yellow
            } else {
                Color::LightGreen
            };
            let y = if tall { center + 4 } else { 1 };
            if self.animating() && tall && !ok && w >= 32 {
                let space = " ".repeat((ms / 42).min(((w - 30) / 2) as u128) as usize);
                let banner = format!(
                    "╲  {space}█▄ ▄█  ███  █▀▀  █▀▀{space}  ╱\n × {space}█ ▀ █   █   ▀▀█  ▀▀█{space} × \n╱  {space}█   █  ███  ▄▄█  ▄▄█{space}  ╲"
                );
                f.render_widget(
                    Paragraph::new(banner).centered().fg(color).bold(),
                    row(y - 1, 3),
                );
            } else if self.animating() && tall {
                let spread = (ms / 42).min((w.saturating_sub(20) / 2) as u128) as usize;
                let space = " ".repeat(spread);
                let (l, r) = if ok {
                    ("✦  +", "+  ✦")
                } else {
                    ("╲ ×", "× ╱")
                };
                let burst = format!("{l}{space}  {label}  {space}{r}");
                f.render_widget(Paragraph::new(burst).centered().fg(color).bold(), row(y, 1));
            } else {
                f.render_widget(Paragraph::new(label).centered().fg(color), row(y, 1));
            }
        }
        let help = if w < 42 {
            "Enter 決定  Esc 終了"
        } else if self.quiet {
            "Enter 決定   M 演出オン   Esc 終了"
        } else {
            "Enter 決定   M 演出オフ   Esc 終了"
        };
        f.render_widget(Paragraph::new(help).centered().dark_gray(), row(h - 1, 1));
    }
}

// 3×5 bitmap digits. Half blocks fit two pixel rows in a single terminal cell.
const DIGITS: [[u8; 5]; 11] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 2, 2, 2],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
    [0, 2, 0, 2, 0],
];
fn clock(time: &str, ratio: f64, width: u16) -> (String, Color) {
    let large = ratio <= 0.2 && time.len() * 7 - 1 <= width as usize;
    let color = if ratio <= 0.2 {
        Color::LightRed
    } else if ratio <= 0.5 {
        Color::Yellow
    } else {
        Color::Cyan
    };
    if ratio > 0.5 || time.len() * 4 - 1 > width as usize {
        return (time.to_owned(), color);
    }
    let mut out = String::new();
    for y in (0..5).step_by(if large { 1 } else { 2 }) {
        if y > 0 {
            out.push('\n')
        }
        for (i, b) in time.bytes().enumerate() {
            if i > 0 {
                out.push(' ')
            }
            let glyph = DIGITS[if b == b':' { 10 } else { (b - b'0') as usize }];
            for mask in [4, 2, 1] {
                let upper = glyph[y] & mask != 0;
                if large {
                    out.push_str(if upper { "██" } else { "  " })
                } else {
                    let lower = y < 4 && glyph[y + 1] & mask != 0;
                    out.push(match (upper, lower) {
                        (true, true) => '█',
                        (true, false) => '▀',
                        (false, true) => '▄',
                        _ => ' ',
                    });
                }
            }
        }
    }
    (out, color)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grows_without_clipping() {
        for (ratio, width, lines) in [
            (1., 74, 1),
            (0.5, 74, 3),
            (0.2, 74, 5),
            (0.1, 24, 3),
            (0.1, 18, 1),
        ] {
            let (t, _) = clock("00:12", ratio, width);
            assert_eq!(t.lines().count(), lines);
            assert!(t.lines().all(|l| l.chars().count() <= width as usize));
        }
    }
    #[test]
    fn feedback_keeps_deadline() {
        let mut fx = Effects::default();
        fx.start(Some(60));
        let end = fx.deadline();
        fx.answer(true);
        fx.answer(true);
        assert_eq!(fx.streak, 2);
        fx.answer(false);
        assert_eq!(fx.streak, 0);
        fx.toggle();
        assert!(!fx.animating());
        assert_eq!(end, fx.deadline());
    }
}
