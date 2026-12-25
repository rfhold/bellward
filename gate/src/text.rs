use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as u64)
}

/// RFC 3339 in UTC, with milliseconds.
pub fn iso(ms: u64) -> String {
    let (secs, ms) = (ms / 1000, ms % 1000);
    let (days, s) = (secs / 86400, secs % 86400);
    // Civil date from days, after Howard Hinnant.
    let z = days + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{ms:03}Z",
        s / 3600,
        s / 60 % 60,
        s % 60
    )
}

/// At most `most` characters; the flag tells whether something was cut.
pub fn cut(text: &str, most: usize) -> (String, bool) {
    match text.char_indices().nth(most) {
        Some((i, _)) => (format!("{}...", &text[..i]), true),
        None => (text.into(), false),
    }
}

pub struct Page<'a> {
    pub text: &'a str,
    pub first: usize,
    pub last: usize,
    pub total: usize,
}

/// Whole lines from line `from` (counted from 1), about `most` bytes, at
/// least one line.
pub fn page(text: &str, from: usize, most: usize) -> Page<'_> {
    let total = text.lines().count();
    let first = from.max(1);
    let (mut at, mut start, mut end, mut last) = (0, text.len(), text.len(), first - 1);
    for (i, line) in text.split_inclusive('\n').enumerate() {
        let n = i + 1;
        if n == first {
            (start, end) = (at, at);
        }
        if n >= first {
            if n > first && at + line.len() - start > most {
                break;
            }
            end = at + line.len();
            last = n;
        }
        at += line.len();
    }
    Page {
        text: &text[start..end],
        first,
        last,
        total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates() {
        assert_eq!(iso(0), "1970-01-01T00:00:00.000Z");
        assert_eq!(iso(951_782_400_000), "2000-02-29T00:00:00.000Z");
        assert_eq!(iso(1_798_761_599_123), "2026-12-31T23:59:59.123Z");
    }

    #[test]
    fn pages_join_to_the_whole() {
        let text = (1..=100).map(|i| format!("line {i}\n")).collect::<String>();
        let (mut from, mut whole) = (1, String::new());
        loop {
            let p = page(&text, from, 100);
            whole.push_str(p.text);
            if p.last == p.total {
                break;
            }
            from = p.last + 1;
        }
        assert_eq!(whole, text);
        assert_eq!(page(&text, 500, 100).text, "");
        assert_eq!(page("", 1, 100).total, 0);
        assert_eq!(cut("abcd", 2), ("ab...".into(), true));
    }
}
