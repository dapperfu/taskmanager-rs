//! Whole-disk rows from `/proc/diskstats`. Partitions are excluded when a parent disk exists.
//! Implements: SSS014

use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct DiskCounters {
    pub name: String,
    pub read_sectors: u64,
    pub write_sectors: u64,
}

pub fn read_diskstats(root: &Path) -> Vec<DiskCounters> {
    let text = match fs::read_to_string(root.join("diskstats")) {
        Ok(t) => t,
        Err(_) => return Vec::new(),
    };
    let mut rows = Vec::new();
    for line in text.lines() {
        let p: Vec<&str> = line.split_whitespace().collect();
        if p.len() < 14 {
            continue;
        }
        let name = p[2];
        // major minor name ... sectors are field 6 (index 5) read and field 10 (index 9) write
        let read_sectors: u64 = p[5].parse().unwrap_or(0);
        let write_sectors: u64 = p[9].parse().unwrap_or(0);
        rows.push(DiskCounters {
            name: name.to_string(),
            read_sectors,
            write_sectors,
        });
    }
    let names: Vec<String> = rows.iter().map(|r| r.name.clone()).collect();
    rows.retain(|r| !is_partition(&r.name, &names));
    rows
}

fn is_partition(name: &str, names: &[String]) -> bool {
    names.iter().any(|parent| {
        parent != name
            && name.starts_with(parent)
            && name.len() > parent.len()
            && name
                .as_bytes()
                .get(parent.len())
                .is_some_and(|b| b.is_ascii_digit())
    })
}
