use std::process::Command;

use crate::{Error, RunArgs, archives::Extractor};

pub struct TarZst;

impl Extractor for TarZst {
    fn list_entries(&self, src: &str) -> Result<String, Error> {
        // tar --use-compress-program='zstd -d -q -c' -tf <src>
        let mut cmd = Command::new("tar");
        cmd.arg(format!(
            "--use-compress-program={}",
            zstd_decompress_program(None)
        ));
        let output = cmd.args(["-tf", src]).output()?;
        if !output.status.success() {
            return Err(Error::CommandFailed("tar", output.status.code()));
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    fn extract_unchecked(&self, src: &str, dst: &str, opt: &RunArgs) -> Result<(), Error> {
        // tar --use-compress-program='zstd -d -q -c -T<N>' -xf <src> -C <dst>
        let mut cmd = Command::new("tar");

        if opt.preserve_perm_timestamp {
            cmd.arg("-p");
        }
        if opt.overwrite {
            cmd.arg("--overwrite");
        }

        cmd.arg(format!(
            "--use-compress-program={}",
            zstd_decompress_program(opt.threads)
        ));

        let status = cmd.args(["-xf", src, "-C", dst]).status()?;
        if !status.success() {
            return Err(Error::CommandFailed("tar", status.code()));
        }
        Ok(())
    }
}

fn zstd_decompress_program(threads: Option<usize>) -> String {
    let mut s = String::from("zstd -d -q -c");
    if let Some(n) = threads {
        s.push_str(&format!(" -T{n}"));
    }
    s
}
