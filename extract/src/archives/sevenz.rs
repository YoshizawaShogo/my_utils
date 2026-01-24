use std::process::Command;

use crate::{Error, RunArgs, archives::Extractor};

pub struct SevenZ;

impl Extractor for SevenZ {
    fn list_entries(&self, src: &str) -> Result<String, Error> {
        let output = Command::new("7z").args(["l", src]).output()?;
        if !output.status.success() {
            return Err(Error::CommandFailed("7z", output.status.code()));
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    fn extract_unchecked(&self, src: &str, dst: &str, opt: RunArgs) -> Result<(), Error> {
        let mut cmd = Command::new("7z");

        cmd.arg("x");
        if opt.overwrite {
            cmd.arg("-y");
        }

        let status = cmd.args([src, &format!("-o{dst}")]).status()?;
        if !status.success() {
            return Err(Error::CommandFailed("7z", status.code()));
        }
        Ok(())
    }
}
