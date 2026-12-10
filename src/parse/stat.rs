//! `/proc/PID/stat` parser. The comm field is the span from the first '(' to the last ')'.
//! Implements: SSS004, SSS005, SSS025

use crate::error::UnavailableReason;
use crate::model::process::{ProcState, ProcessKey, Sample};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatFields {
    pub key: ProcessKey,
    pub name: String,
    pub state: ProcState,
    pub ppid: u32,
    pub utime: u64,
    pub stime: u64,
    pub threads: u32,
    pub start_ticks: u64,
    pub vsize: u64,
    pub rss_pages: u64,
}

pub fn parse_stat(bytes: &[u8]) -> Result<StatFields, UnavailableReason> {
    let open = bytes
        .iter()
        .position(|b| *b == b'(')
        .ok_or(UnavailableReason::Malformed)?;
    let close = bytes
        .iter()
        .rposition(|b| *b == b')')
        .ok_or(UnavailableReason::Malformed)?;
    if close <= open {
        return Err(UnavailableReason::Malformed);
    }
    let pid = parse_u32(&bytes[..open]).ok_or(UnavailableReason::Malformed)?;
    let name = String::from_utf8_lossy(&bytes[open + 1..close]).into_owned();
    let rest = bytes.get(close + 1..).ok_or(UnavailableReason::Malformed)?;
    let rest = trim_ascii(rest);
    let fields: Vec<&[u8]> = split_ws(rest);
    // After comm, field 3 is state (index 0). Field 22 starttime is index 19.
    if fields.len() < 22 {
        return Err(UnavailableReason::Malformed);
    }
    let state_b = *fields[0].first().ok_or(UnavailableReason::Malformed)?;
    let ppid = parse_u32(fields[1]).ok_or(UnavailableReason::Malformed)?;
    let utime = parse_u64(fields[11]).ok_or(UnavailableReason::Malformed)?;
    let stime = parse_u64(fields[12]).ok_or(UnavailableReason::Malformed)?;
    let threads = parse_u32(fields[17]).ok_or(UnavailableReason::Malformed)?;
    let start_ticks = parse_u64(fields[19]).ok_or(UnavailableReason::Malformed)?;
    let vsize = parse_u64(fields[20]).ok_or(UnavailableReason::Malformed)?;
    let rss_pages = parse_i64_as_u64(fields[21]).ok_or(UnavailableReason::Malformed)?;
    if pid == 0 {
        return Err(UnavailableReason::Malformed);
    }
    Ok(StatFields {
        key: ProcessKey { pid, start_ticks },
        name: sanitize_name(&name),
        state: ProcState::from_char(state_b),
        ppid,
        utime,
        stime,
        threads,
        start_ticks,
        vsize,
        rss_pages,
    })
}

fn sanitize_name(name: &str) -> String {
    let mut out = String::new();
    for ch in name.chars().take(256) {
        if ch.is_control() {
            out.push(' ');
        } else {
            out.push(ch);
        }
    }
    out
}

fn trim_ascii(bytes: &[u8]) -> &[u8] {
    let start = bytes
        .iter()
        .position(|b| !b.is_ascii_whitespace())
        .unwrap_or(bytes.len());
    let end = bytes
        .iter()
        .rposition(|b| !b.is_ascii_whitespace())
        .map(|i| i + 1)
        .unwrap_or(0);
    if start >= end {
        &[]
    } else {
        &bytes[start..end]
    }
}

fn split_ws(bytes: &[u8]) -> Vec<&[u8]> {
    bytes
        .split(|b| b.is_ascii_whitespace())
        .filter(|p| !p.is_empty())
        .collect()
}

fn parse_u32(bytes: &[u8]) -> Option<u32> {
    std::str::from_utf8(bytes).ok()?.trim().parse().ok()
}

fn parse_u64(bytes: &[u8]) -> Option<u64> {
    std::str::from_utf8(bytes).ok()?.trim().parse().ok()
}

fn parse_i64_as_u64(bytes: &[u8]) -> Option<u64> {
    let v: i64 = std::str::from_utf8(bytes).ok()?.trim().parse().ok()?;
    if v < 0 {
        None
    } else {
        Some(v as u64)
    }
}

pub fn sample_or_unknown<T>(value: Option<T>, reason: UnavailableReason) -> Sample<T> {
    match value {
        Some(v) => Sample::Known(v),
        None => Sample::Unknown(reason),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tail() -> &'static str {
        " S 1 1 1 0 -1 0 0 0 0 0 10 5 0 0 20 0 3 0 4242 4096 10 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0 0"
    }

    #[test]
    fn spaces_and_parentheses() {
        // T-002
        let line = format!("42 (my proc (a)){}", tail());
        let s = parse_stat(line.as_bytes()).unwrap();
        assert_eq!(s.key.pid, 42);
        assert_eq!(s.name, "my proc (a)");
        assert_eq!(s.start_ticks, 4242);
        assert_eq!(s.utime, 10);
        assert_eq!(s.stime, 5);
        assert_eq!(s.threads, 3);
        assert_eq!(s.ppid, 1);
    }

    #[test]
    fn invalid_utf8_and_truncated() {
        let mut raw = b"7 (".to_vec();
        raw.extend_from_slice(&[0xff, 0xfe]);
        raw.extend(format!("){}", tail()).into_bytes());
        let s = parse_stat(&raw).unwrap();
        assert_eq!(s.key.pid, 7);
        assert!(parse_stat(b"nope").is_err());
        assert!(parse_stat(b"1 (x) S 1").is_err());
    }

    #[test]
    fn property_no_panic() {
        // T-079
        let samples: [&[u8]; 4] = [b"", b"(", b"1 (a) S", &[0xff, 0xfe, b'(', b')']];
        for s in samples {
            let _ = parse_stat(s);
        }
    }
}
