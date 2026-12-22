use super::Question;
use rand::random_range as pick;
use rusqlite::{Connection, Result};

fn reserve(db: &Connection, op: char, mut a: i64, mut b: i64) -> Result<Option<Question>> {
    if matches!(op, '+' | '×') && a > b {
        std::mem::swap(&mut a, &mut b);
    }
    let expr = format!("{a} {op} {b}");
    if db.execute(
        "INSERT INTO seen(expr) VALUES (?) ON CONFLICT(expr) DO NOTHING",
        [&expr],
    )? == 0
    {
        return Ok(None);
    }
    let (answer, hint) = match op {
        '+' => (a + b, format!("{} − {b} = {a}", a + b)),
        '−' => (a - b, format!("{} + {b} = {a}", a - b)),
        '×' => (a * b, format!("{} ÷ {b} = {a}", a * b)),
        '÷' => (a / b, format!("{} × {b} = {a}", a / b)),
        _ => unreachable!(),
    };
    Ok(Some(Question::new(
        format!("{expr} = ?"),
        answer,
        format!("検算  {hint}"),
    )))
}

pub fn next(db: &Connection, level: i64) -> Result<Question> {
    let op = ['+', '−', '×', '÷'][pick(0..4)];
    let mut lo = 2;
    let mut hi = match op {
        '×' | '÷' => 6 + level * 3,
        _ => level * 15,
    };
    loop {
        let width = hi - lo + 1;
        let start = pick(0..width * width);
        for offset in 0..width * width {
            let index = (start + offset) % (width * width);
            let x = lo + index / width;
            let y = lo + index % width;
            let a = match op {
                '÷' => x * y,
                '−' => x + y,
                _ => x,
            };
            if let Some(q) = reserve(db, op, a, y)? {
                return Ok(q);
            }
        }
        lo = hi + 1;
        hi += 10;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commutative() {
        let db = Connection::open_in_memory().unwrap();
        super::super::init(&db).unwrap();
        for op in ['+', '×'] {
            assert!(reserve(&db, op, 3, 7).unwrap().is_some());
            assert!(reserve(&db, op, 7, 3).unwrap().is_none());
        }
        assert_eq!(reserve(&db, '÷', 12, 3).unwrap().unwrap().answer, "4");
        assert_eq!(reserve(&db, '−', 12, 3).unwrap().unwrap().answer, "9");
    }
    #[test]
    fn expands_and_shares_levels() {
        let db = Connection::open_in_memory().unwrap();
        super::super::init(&db).unwrap();
        let mut seen = std::collections::HashSet::new();
        for i in 0..800 {
            let q = next(&db, if i % 5 == 0 { 2 } else { 1 }).unwrap();
            assert!(seen.insert(q.text));
        }
    }
}
