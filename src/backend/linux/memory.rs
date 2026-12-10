//! `/proc/meminfo` in kibibytes converted to bytes.
//! Implements: SSS013

use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::error::UnavailableReason;
use crate::model::metrics::ram_used;
use crate::model::process::Sample;
use crate::model::snapshot::MemorySample;

pub fn read_memory(root: &Path) -> MemorySample {
    let text = match fs::read_to_string(root.join("meminfo")) {
        Ok(t) => t,
        Err(_) => {
            return unknown_mem(UnavailableReason::NotFound);
        }
    };
    let mut map = HashMap::new();
    for line in text.lines() {
        let Some((k, rest)) = line.split_once(':') else {
            continue;
        };
        let tok = rest.split_whitespace().next().unwrap_or("");
        if let Ok(v) = tok.parse::<u64>() {
            map.insert(k.to_string(), v.saturating_mul(1024));
        }
    }
    let total = req(&map, "MemTotal");
    let available = req(&map, "MemAvailable");
    let used = match (&total, &available) {
        (Sample::Known(t), Sample::Known(a)) => ram_used(*t, *a),
        _ => Sample::Unknown(UnavailableReason::Malformed),
    };
    let swap_total = req(&map, "SwapTotal");
    let swap_free = req(&map, "SwapFree");
    let swap_used = match (&swap_total, &swap_free) {
        (Sample::Known(t), Sample::Known(f)) => ram_used(*t, *f),
        _ => Sample::Unknown(UnavailableReason::Malformed),
    };
    MemorySample {
        total,
        available,
        used,
        swap_total,
        swap_free,
        swap_used,
    }
}

fn req(map: &HashMap<String, u64>, key: &str) -> Sample<u64> {
    match map.get(key) {
        Some(v) => Sample::Known(*v),
        None => Sample::Unknown(UnavailableReason::Malformed),
    }
}

fn unknown_mem(r: UnavailableReason) -> MemorySample {
    MemorySample {
        total: Sample::Unknown(r.clone()),
        available: Sample::Unknown(r.clone()),
        used: Sample::Unknown(r.clone()),
        swap_total: Sample::Unknown(r.clone()),
        swap_free: Sample::Unknown(r.clone()),
        swap_used: Sample::Unknown(r),
    }
}
