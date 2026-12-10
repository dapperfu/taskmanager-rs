//! `/proc/stat` CPU lines. Guest fields are parsed and not added into the total.
//! Implements: SSS011

use std::fs;
use std::path::Path;

use crate::error::UnavailableReason;
use crate::model::metrics::CpuCounters;

pub fn read_cpu(root: &Path) -> Result<(CpuCounters, Vec<CpuCounters>), UnavailableReason> {
    let text = fs::read_to_string(root.join("stat")).map_err(|_| UnavailableReason::NotFound)?;
    let mut total = None;
    let mut cores = Vec::new();
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let label = parts.next().unwrap_or("");
        if label == "cpu" {
            total = Some(parse_cpu_parts(parts)?);
        } else if label.starts_with("cpu") {
            cores.push(parse_cpu_parts(parts)?);
        }
    }
    Ok((total.ok_or(UnavailableReason::Malformed)?, cores))
}

fn parse_cpu_parts<'a>(
    parts: impl Iterator<Item = &'a str>,
) -> Result<CpuCounters, UnavailableReason> {
    let nums: Vec<u64> = parts
        .map(|p| p.parse::<u64>().map_err(|_| UnavailableReason::Malformed))
        .collect::<Result<_, _>>()?;
    if nums.len() < 8 {
        return Err(UnavailableReason::Malformed);
    }
    Ok(CpuCounters {
        user: nums[0],
        nice: nums[1],
        system: nums[2],
        idle: nums[3],
        iowait: nums[4],
        irq: nums[5],
        softirq: nums[6],
        steal: nums[7],
        guest: nums.get(8).copied().unwrap_or(0),
        guest_nice: nums.get(9).copied().unwrap_or(0),
    })
}

pub fn online_logical_cpus(sys_root: &Path) -> Result<u32, UnavailableReason> {
    let text = fs::read_to_string(sys_root.join("devices/system/cpu/online"))
        .map_err(|_| UnavailableReason::NotFound)?;
    Ok(count_cpu_list(text.trim()))
}

pub fn count_cpu_list(spec: &str) -> u32 {
    let mut n = 0u32;
    for part in spec.split(',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        if let Some((a, b)) = part.split_once('-') {
            if let (Ok(a), Ok(b)) = (a.parse::<u32>(), b.parse::<u32>()) {
                n = n.saturating_add(b.saturating_sub(a).saturating_add(1));
            }
        } else if part.parse::<u32>().is_ok() {
            n = n.saturating_add(1);
        }
    }
    n
}
