use crate::{
    Error, RunArgs,
    archives::{Extractor, RunFn},
};

pub struct TarBz2;

impl Extractor for TarBz2 {
    fn list_entries(&self, run: RunFn, work: &str, src: &str) -> Result<String, Error> {
        let output = run(work, &["tar", "-tjf", src])?;
        if !output.status.success() {
            return Err(Error::CommandFailed {
                cmd: "tar",
                status: output.status.code(),
                stderr: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            });
        }
        Ok(String::from_utf8(output.stdout)?)
    }

    fn extract_unchecked(
        &self,
        run: RunFn,
        work: &str,
        src: &str,
        dst: &str,
        opt: &RunArgs,
    ) -> Result<Vec<String>, Error> {
        let mut cmd: Vec<String> = vec!["tar".into(), "-xvjf".into()];

        if opt.preserve_perm_timestamp {
            cmd.push("-p".into());
        }
        if opt.overwrite {
            cmd.push("--overwrite".into());
        }

        cmd.push(src.into());
        cmd.push("-C".into());
        cmd.push(dst.into());

        let cmd_ref: Vec<&str> = cmd.iter().map(|s| s.as_str()).collect();
        let output = run(work, &cmd_ref)?;

        if !output.status.success() {
            return Err(Error::CommandFailed {
                cmd: "tar",
                status: output.status.code(),
                stderr: Some(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            });
        }

        Ok(String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(|s| s.to_string())
            .collect())
    }
}
