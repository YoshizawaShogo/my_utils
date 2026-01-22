use std::process::Command;

use crate::{utils::path_safety, Error, RunArgs};

pub fn list_entries(src: &str) -> Result<String, Error> {
    let output = Command::new("tar").args(["-tf", src]).output()?;
    if !output.status.success() {
        return Err(Error::CommandFailed("tar", output.status.code()));
    }
    Ok(String::from_utf8(output.stdout)?)
}

pub fn ensure_safe_entries(src: &str) -> Result<(), Error> {
    let listing = list_entries(src)?;
    path_safety::ensure_safe_entries_from_listing(&listing)
}

fn extract_unchecked(src: &str, dst: &str, opt: RunArgs) -> Result<(), Error> {
    let mut cmd = Command::new("tar");

    if opt.preserve_perm_timestamp {
        cmd.arg("-p");
    }
    if opt.overwrite {
        cmd.arg("--overwrite");
    }

    let status = cmd.args(["-xf", src, "-C", dst]).status()?;
    if !status.success() {
        return Err(Error::CommandFailed("tar", status.code()));
    }
    Ok(())
}

pub fn extract(src: &str, dst: &str, opt: RunArgs) -> Result<(), Error> {
    ensure_safe_entries(src)?;
    extract_unchecked(src, dst, opt)
}

fn compress_unchecked(src: &str, dst: &str, _: RunArgs) -> Result<(), Error> {
    let status = Command::new("tar").args(["-cf", dst, src]).status()?;
    if !status.success() {
        return Err(Error::CommandFailed("tar", status.code()));
    }
    Ok(())
}

pub fn compress(src: &str, dst: &str, opt: RunArgs) -> Result<(), Error> {
    if src == "." || !path_safety::is_safe_entry(src) {
        return Err(Error::UnsafePath(src.to_owned()));
    }
    compress_unchecked(src, dst, opt)
}
