mod calc;
mod effects;
mod games;
mod ui;
use rusqlite::{Connection, params};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;
use std::{
    env,
    io::{self, IsTerminal, Write},
    time::Instant,
};
use ui::Ui;
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MODES: [(&str, &str); 11] = [
    ("calc", "四則演算"),
    ("memory", "瞬間記憶"),
    ("reverse", "逆唱"),
    ("nback", "Nバック"),
    ("focus", "仲間外れ探し"),
    ("logic", "論理"),
    ("pattern", "数列"),
    ("code", "コード予測"),
    ("words", "連想"),
    ("estimate", "フェルミ推定"),
    ("deep", "深掘り"),
];
const EXTRA: [(&str, &str); 4] = [
    ("quick", "気軽に３問"),
    ("daily", "日替わり５問"),
    ("weak", "苦手を３問"),
    ("stats", "成績を見る"),
];
struct Question {
    text: String,
    answer: String,
    hint: String,
}
impl Question {
    fn new(text: impl Into<String>, answer: impl ToString, hint: String) -> Self {
        Self {
            text: text.into(),
            answer: answer.to_string(),
            hint,
        }
    }
}
fn interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}
fn init(db: &Connection) -> rusqlite::Result<()> {
    db.execute_batch("CREATE TABLE IF NOT EXISTS seen(expr TEXT PRIMARY KEY);
 CREATE TABLE IF NOT EXISTS results(id INTEGER PRIMARY KEY, day TEXT DEFAULT(date('now','localtime')), mode TEXT, ok INTEGER, seconds REAL, level INTEGER);
 CREATE INDEX IF NOT EXISTS history ON results(mode,id);")
}
fn level(db: &Connection, m: &str) -> rusqlite::Result<i64> {
    let mut stmt =
        db.prepare("SELECT level,ok FROM results WHERE mode=? ORDER BY id DESC LIMIT 3")?;
    let rows = stmt
        .query_map([m], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, bool>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let Some(&(current, ok)) = rows.first() else {
        return Ok(1);
    };
    if rows.len() == 3 && rows.iter().all(|row| *row == (current, ok)) {
        Ok((current + if ok { 1 } else { -1 }).clamp(1, 5))
    } else {
        Ok(current)
    }
}
fn overview(db: &Connection) -> rusqlite::Result<String> {
    let (count, xp): (i64, i64) = db.query_row(
        "SELECT count(*),coalesce(sum(5+5*ok),0) FROM results",
        [],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut days=db.prepare("SELECT DISTINCT CAST(julianday(date('now','localtime'))-julianday(day) AS INTEGER) FROM results ORDER BY 1")?;
    let mut streak = 0;
    let mut gap = 0;
    for row in days.query_map([], |r| r.get::<_, i64>(0))? {
        let d = row?;
        if streak == 0 && d == 1 {
            gap = 1
        }
        if d != streak + gap {
            break;
        }
        streak += 1;
    }
    Ok(format!(
        "Lv.{}   {xp} XP   連続 {streak} 日   累計 {count} 問",
        xp / 100 + 1
    ))
}
fn stats(db: &Connection, ui: &mut Ui) -> Result<()> {
    use std::fmt::Write;
    let mut out = String::new();
    writeln!(
        out,
        "{}\n\n直近の実績   回数 / 正答率・自己評価率 / 平均秒数",
        overview(db)?
    )?;
    for (label, period) in [("今日", 0), ("７日", 6), ("30日", 29)] {
        let line:String=db.query_row("SELECT printf('%d 問   %.0f%%   %.1f 秒',count(*),avg(ok)*100,avg(seconds)) FROM results WHERE day>=date('now','localtime',?)",[format!("-{period} days")],|r|r.get(0))?;
        writeln!(out, "{label}  {line}")?;
    }
    writeln!(out, "\n直近７回の実施日")?;
    let mut days=db.prepare("SELECT printf('%s  %d 問   %.0f%%   %.1f 秒',day,count(*),avg(ok)*100,avg(seconds)) FROM results GROUP BY day ORDER BY day DESC LIMIT 7")?;
    for line in days.query_map([], |r| r.get::<_, String>(0))? {
        writeln!(out, "{}", line?)?
    }
    writeln!(out, "\n分野別の全期間成績（* は自己評価）")?;
    for (i, (m, name)) in MODES.iter().enumerate() {
        let line:Option<String>=db.query_row("SELECT CASE WHEN count(*)>0 THEN printf('%d 問   %.0f%%   %.1f 秒',count(*),avg(ok)*100,avg(seconds)) END FROM results WHERE mode=?",[m],|r|r.get(0))?;
        if let Some(s) = line {
            writeln!(out, "{name}{}   {s}", if i >= 8 { " *" } else { "" })?
        }
    }
    ui.title = "成績".into();
    ui.page(&out)
}
fn menu(ui: &mut Ui) -> Result<String> {
    ui.title = "N O U T O R E    /    思考の練習".into();
    let mut options = vec![
        ("60s", "計算  /  60 秒"),
        ("3m", "計算  /  3 分"),
        ("e", "計算  /  無制限"),
    ];
    options.extend(EXTRA);
    options.extend(MODES);
    ui.choose(&options)
}
#[derive(Default)]
struct Score {
    done: usize,
    right: usize,
}
impl Score {
    fn show(&self, ui: &mut Ui, title: &str) -> Result<()> {
        ui.effects = None;
        ui.title = title.into();
        let body = if self.done == 0 {
            "回答なし".into()
        } else {
            format!(
                "{} 問中  {} 問正解\n\n正答率  {:.0}%",
                self.done,
                self.right,
                100. * self.right as f64 / self.done as f64
            )
        };
        ui.page(&body)
    }
}
fn play(
    db: &Connection,
    ui: &mut Ui,
    m: &str,
    progress: &str,
    mut score: Option<&mut Score>,
) -> Result<()> {
    let i = MODES
        .iter()
        .position(|v| v.0 == m)
        .ok_or("不明な分野です。noutore --help を参照してください。")?;
    let l = level(db, m)?;
    ui.title = format!("{}    {progress}", MODES[i].1);
    let mut feedback = String::new();
    let (ok, elapsed) = if i >= 8 {
        let start = Instant::now();
        (games::reflect(ui, m)?, start.elapsed())
    } else {
        let q = if m == "calc" {
            calc::next(db, l)?
        } else {
            games::make(ui, m, l)?
        };
        let start = Instant::now();
        let Some(input) = ui.input(&q.text, true, false)? else {
            return Ok(());
        };
        let elapsed = start.elapsed();
        let ok = input == q.answer;
        if score.is_none() {
            feedback = format!("\n\n{}    {}\n{}", q.text, q.answer, q.hint)
        }
        (ok, elapsed)
    };
    let seconds = elapsed.as_secs_f64();
    db.execute(
        "INSERT INTO results(mode,ok,seconds,level) VALUES(?,?,?,?)",
        params![m, ok, seconds, l],
    )?;
    if let Some(sc) = score.as_mut() {
        sc.done += 1;
        sc.right += usize::from(ok);
        if let Some(fx) = &mut ui.effects {
            fx.answer(ok)
        }
    } else {
        let label = if i >= 8 {
            "記録しました"
        } else if ok {
            "正解！"
        } else {
            "惜しい！"
        };
        ui.page(&format!("{label}    {seconds:.1} 秒{feedback}"))?;
    }
    Ok(())
}
fn marathon(db: &Connection, ui: &mut Ui, seconds: Option<u64>) -> Result<()> {
    if !interactive() {
        return Err("連続計算には対話端末が必要です".into());
    }
    ui.effects.get_or_insert_default().start(seconds);
    let mut score = Score::default();
    while !ui.expired() {
        let progress = format!("{} 問目", score.done + 1);
        if let Err(e) = play(db, ui, "calc", &progress, Some(&mut score)) {
            if interrupted(e.as_ref()) {
                return score.show(ui, "連続計算  /  終了");
            }
            return Err(e);
        }
    }
    score.show(ui, "時間終了")
}
fn interrupted(e: &(dyn std::error::Error + 'static)) -> bool {
    e.downcast_ref::<io::Error>()
        .is_some_and(|x| x.kind() == io::ErrorKind::Interrupted)
}
fn run() -> Result<()> {
    let mut cmd = env::args().nth(1).unwrap_or_default();
    if matches!(cmd.as_str(), "--help" | "-h" | "help") {
        let mut out = io::stdout().lock();
        writeln!(out, "noutore [分野名 [問題数]]    q で終了")?;
        writeln!(out, "noutore calc --time 秒数  /  noutore calc --endless")?;
        for (m, name) in EXTRA.iter().chain(&MODES) {
            writeln!(out, "{m:<12}{name}")?
        }
        return Ok(());
    }
    #[cfg(windows)]
    let (base, folder) = ("LOCALAPPDATA", "noutore");
    #[cfg(not(windows))]
    let (base, folder) = ("HOME", ".local/share/brain");
    let dir = std::path::PathBuf::from(
        env::var_os(base)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| format!("{base} が未設定です"))?,
    )
    .join(folder);
    let mut builder = std::fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.recursive(true).create(&dir)?;
    let db = Connection::open(dir.join("brain.db"))?;
    init(&db)?;
    let mut ui = Ui::new()?;
    if cmd.is_empty() {
        cmd = menu(&mut ui)?;
    }
    match cmd.as_str() {
        "60s" => return marathon(&db, &mut ui, Some(60)),
        "3m" => return marathon(&db, &mut ui, Some(180)),
        "e" => return marathon(&db, &mut ui, None),
        _ => {}
    }
    let mut args = env::args().skip(2);
    let count = match args.next() {
        None => 1,
        Some(n) if cmd == "calc" && n == "--endless" && args.next().is_none() => {
            return marathon(&db, &mut ui, None);
        }
        Some(n) if cmd == "calc" && n == "--time" => {
            let seconds = args
                .next()
                .and_then(|v| v.parse::<u64>().ok())
                .filter(|s| (1..=86400).contains(s) && args.next().is_none())
                .ok_or("秒数は 1〜86400 で指定してください")?;
            return marathon(&db, &mut ui, Some(seconds));
        }
        Some(n) if MODES.iter().any(|v| v.0 == cmd) && args.next().is_none() => n
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=100).contains(n))
            .ok_or("問題数は 1〜100 で指定してください")?,
        _ => return Err("問題数は個別の分野だけに指定できます".into()),
    };
    let plan = match cmd.as_str() {
        "stats" => return stats(&db, &mut ui),
        "quick" => vec!["calc", "focus", "pattern"],
        "daily" => {
            let d: usize = db.query_row(
                "SELECT CAST(julianday(date('now','localtime')) AS INTEGER)",
                [],
                |r| r.get::<_, i64>(0).map(|v| v as usize),
            )?;
            vec![
                "calc",
                MODES[1 + d % 3].0,
                MODES[4 + d % 2].0,
                MODES[6 + d / 2 % 2].0,
                MODES[8 + d / 3 % 3].0,
            ]
        }
        "weak" => {
            let mut stmt = db.prepare(
                "SELECT mode FROM results GROUP BY mode ORDER BY avg(ok),max(id) LIMIT 3",
            )?;
            let weak = stmt
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            if weak.is_empty() {
                vec!["calc", "focus", "pattern"]
            } else {
                for (idx, m) in weak.iter().cycle().take(3).enumerate() {
                    play(&db, &mut ui, m, &format!("{}/3", idx + 1), None)?
                }
                return Ok(());
            }
        }
        m => vec![m; count],
    };
    for (idx, m) in plan.iter().enumerate() {
        play(
            &db,
            &mut ui,
            m,
            &format!("{}/{}", idx + 1, plan.len()),
            None,
        )?
    }

    Ok(())
}
fn main() {
    if let Err(e) = run() {
        if e.is::<ui::Cancel>() {
            return;
        }
        if e.downcast_ref::<io::Error>()
            .is_some_and(|x| x.kind() == io::ErrorKind::BrokenPipe)
        {
            return;
        }
        if e.downcast_ref::<io::Error>()
            .is_some_and(|x| x.kind() == io::ErrorKind::Interrupted)
        {
            return;
        }
        eprintln!("noutore: {e}");
        std::process::exit(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn progression() -> Result<()> {
        let db = Connection::open_in_memory()?;
        init(&db)?;
        for (ok, expected) in [
            (true, 1),
            (true, 1),
            (true, 2),
            (false, 2),
            (false, 2),
            (false, 1),
        ] {
            let l = level(&db, "calc")?;
            db.execute(
                "INSERT INTO results(mode,ok,level) VALUES('calc',?,?)",
                params![ok, l],
            )?;
            assert_eq!(level(&db, "calc")?, expected);
            assert_eq!(level(&db, "focus")?, 1);
        }
        assert!(overview(&db)?.contains("45 XP   連続 1 日"));
        Ok(())
    }
}
