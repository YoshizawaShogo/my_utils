use std::path::{Component, Path};

use crate::Error;

pub fn is_safe_entry(path: &str) -> bool {
    let p = Path::new(path);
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
