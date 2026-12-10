//! `/proc/net/dev` byte counters.
//! Implements: SSS014

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct NetCounters {
    pub name: String,
    pub rx: u64,
    pub tx: u64,
}

pub fn read_netdev(root: &Path) -> Vec<NetCounters> {
    let text = match fs::read_to_string(root.join("net/dev")) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    for line in text.lines().skip(2) {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        let nums: Vec<u64> = rest
            .split_whitespace()
            .filter_map(|t| t.parse().ok())
            .collect();
        if nums.len() < 9 {
            continue;
        }
        out.push(NetCounters {
            name: name.trim().to_string(),
            rx: nums[0],
            tx: nums[8],
        });
    }
    out
}
