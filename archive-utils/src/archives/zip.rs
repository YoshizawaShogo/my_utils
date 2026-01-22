use std::process::Command;

use crate::{Error, RunArgs, utils::path_safety};

pub fn ensure_safe_entries(src: &str) -> Result<(), Error> {
    let output = Command::new("unzip").args(["-Z", "-1", src]).output()?;
    if !output.status.success() {
        return Err(Error::CommandFailed("unzip -Z -1", output.status.code()));
    }
    let listing = String::from_utf8(output.stdout)?;
    path_safety::ensure_safe_entries_from_listing(&listing)
}

pub fn extract(src: &str, dst: &str, opt: RunArgs) -> Result<(), Error> {
    let mut cmd = Command::new("unzip");

    if opt.preserve_perm_timestamp {
        cmd.arg("-K");
    }

    let status = cmd.args([src, "-d", dst]).status()?;

    if !status.success() {
        return Err(Error::CommandFailed("unzip", status.code()));
    }
    Ok(())
}

pub fn compress(src: &str, dst: &str, _: RunArgs) -> Result<(), Error> {
    let status = Command::new("zip").args(["-r", dst, src]).status()?;
    if !status.success() {
        return Err(Error::CommandFailed("zip", status.code()));
    }
    Ok(())
}
