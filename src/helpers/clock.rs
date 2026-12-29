use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// The moment that session transcripts write as 2026-12-29T06:48:52.388Z.
pub fn ms(iso: &str) -> Option<u64> {
    let found = re!(r"^(20\d\d)-(\d\d)-(\d\d)T(\d\d):(\d\d):(\d\d)\.(\d{3})Z$").captures(iso)?;
    let [year, month, day, hour, minute, second, ms] = std::array::from_fn(|at| found[at + 1].parse::<u64>().unwrap_or(0));
    // Years that begin in March end with the day only some of them have.
    let (year, month) = if month < 3 { (year - 1, month + 9) } else { (year, month - 3) };
    let days = 365 * year + year / 4 - year / 100 + year / 400 + (153 * month + 2) / 5 + day - 719_469;
    Some((((days * 24 + hour) * 60 + minute) * 60 + second) * 1000 + ms)
}
