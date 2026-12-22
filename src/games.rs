use super::{Question, Result, Ui};
use rand::random_range as pick;
pub fn make(ui: &mut Ui, mode: &str, l: i64) -> Result<Question> {
    let a = pick(2..=6 * l);
    let b = pick(2..=4 * l);
    let n = l + 2;
    let q = match mode {
        "memory" | "reverse" | "nback" => {
            let digits: String = (0..n + 1).map(|_| pick('0'..='9')).collect();
            let task = match mode {
                "memory" => "同じ順に入力",
                "reverse" => "逆順に入力",
                _ => "最後の数字と指定回数前の数字を比較",
            };
            let back = l.min(3) as usize;
            let intro = if mode == "nback" {
                format!("{back} 個前と同じなら 1、違えば 0")
            } else {
                task.to_owned()
            };
            ui.input(&format!("{intro}。Enter で表示"), false, true)?;
            if mode == "nback" {
                let mut seq = digits.into_bytes();
                let old = seq[seq.len() - 1 - back];
                let same = pick(0..2) == 1;
                *seq.last_mut().unwrap() = if same {
                    old
                } else {
                    b'0' + (old - b'0' + pick(1..10)) % 10
                };
                for d in &seq {
                    ui.flash(&(*d as char).to_string(), 850)?;
                    ui.flash("", 130)?;
                }
                Question::new(
                    format!("最後は {back} 個前と同じ？ 1 / 0"),
                    u8::from(same),
                    format!("並びは {}", String::from_utf8(seq)?),
                )
            } else {
                ui.flash(&digits, 3000)?;
                let answer = if mode == "reverse" {
                    digits.chars().rev().collect()
                } else {
                    digits.clone()
                };
                Question::new(task, answer, format!("元の数字は {digits}"))
            }
        }
        "focus" => {
            let size = (5 + l) as usize;
            let target = pick(0..size * size);
            let rows = (0..size)
                .map(|r| {
                    format!(
                        "{}   {}",
                        r + 1,
                        (0..size)
                            .map(|c| if r * size + c == target { "O " } else { "Q " })
                            .collect::<String>()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            Question::new(
                format!("{rows}\nO がある行は？"),
                target / size + 1,
                format!("左から {} 列目です。", target % size + 1),
            )
        }
        "logic" => {
            let total = a + 2 * b;
            let legs = a * 2 + b * 8;
            Question::new(
                format!("鶴と亀が合計 {total} 匹、足は {legs} 本。亀は何匹？"),
                2 * b,
                format!("全て鶴と仮定して ({legs} − 2 × {total}) ÷ 2"),
            )
        }
        "pattern" => {
            let step = if l > 1 { pick(1..=l) } else { 0 };
            let term = |i: i64| a + i * b + step * i * (i - 1) / 2;
            let list = (0..5)
                .map(|i| term(i).to_string())
                .collect::<Vec<_>>()
                .join(", ");
            Question::new(
                format!("{list}, ?"),
                term(5),
                format!("差は {b} から始まり、毎回 {step} ずつ増えます。"),
            )
        }
        "code" => {
            let mut x = a;
            let mut trace = a.to_string();
            for i in 0..n {
                x = x * 2 - i;
                trace.push_str(&format!(" → {x}"));
            }
            Question::new(
                format!(
                    "let x = {a};\nfor (let i = 0; i < {n}; i++) {{ x = x * 2 - i; }}\nconsole.log(x);"
                ),
                x,
                trace,
            )
        }
        _ => unreachable!(),
    };
    Ok(q)
}

pub fn reflect(ui: &mut Ui, mode: &str) -> Result<bool> {
    let path = std::env::current_exe()?
        .parent()
        .unwrap()
        .join("questions/prompts.json");
    let data = if path.exists() {
        std::fs::read_to_string(path)?
    } else {
        include_str!("../questions/prompts.json").to_owned()
    };
    let json: std::collections::HashMap<String, Vec<String>> = serde_json::from_str(&data)?;
    let list = json
        .get(mode)
        .filter(|v| !v.is_empty())
        .ok_or("問題がありません")?;
    let topic = &list[pick(0..list.len())];
    let steps: &[&str] = match mode {
        "deep" => &[
            "今の仮説は？",
            "根拠は？",
            "反例を一つ挙げると？",
            "それを踏まえた結論は？",
        ],
        "estimate" => &[
            "どんな要素に分けますか？",
            "各要素の仮定と計算式は？",
            "単位を含む結論と、結果を最も左右する仮定は？",
        ],
        _ => &["五つ挙げてください。", "別の視点でもう二つ挙げてください。"],
    };
    for s in steps {
        ui.ask(&format!("{topic}\n\n{s}"))?;
    }
    loop {
        match ui.ask("自己評価   1 手応えあり / 0 もう一度 > ")?.as_str() {
            "1" => return Ok(true),
            "0" => return Ok(false),
            _ => continue,
        }
    }
}
