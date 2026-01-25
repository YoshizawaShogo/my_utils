use std::path::{Component, Path};

use crate::Error;

fn is_safe_entry(raw: &str) -> bool {
    let s = raw.trim();
    if s.is_empty() || s == "." || s == "./" {
        return false;
    }
    if s.chars().any(|c| c == '\0' || c == '\n' || c == '\r') {
        return false;
    }

    // zip/7z 由来の Windows区切り対策
    let s = s.replace('\\', "/");

    // UNC / network path っぽいのは拒否
    if s.starts_with("//") {
        return false;
    }

    // "C:" みたいなドライブ表記を雑に拒否（UnixだとPrefix判定に乗らない）
    if s.len() >= 2 && s.as_bytes()[1] == b':' && s.as_bytes()[0].is_ascii_alphabetic() {
        return false;
    }

    let p = Path::new(&s);
    if p.is_absolute() {
        return false;
    }

    let mut depth: i32 = 0;
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::Normal(_) => depth += 1,
            Component::ParentDir => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

pub fn ensure_safe_entries_from_listing(listing: &str) -> Result<(), Error> {
    for line in listing
        .lines()
        .map(|s| s.trim_end_matches('\r'))
        .filter(|s| !s.is_empty())
    {
        if !is_safe_entry(line) {
            return Err(Error::UnsafePath(line.to_owned()));
        }
    }
    Ok(())
}
