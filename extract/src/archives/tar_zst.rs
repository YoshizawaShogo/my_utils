use crate::{
    Error, RunArgs,
    archives::{Extractor, RunFn},
};

pub struct TarZst;

impl Extractor for TarZst {
    fn list_entries(&self, run: RunFn, work: &str, src: &str) -> Result<String, Error> {
        // tar --use-compress-program='zstd -d -q -c' -tf <src>
        let use_prog = format!("--use-compress-program={}", zstd_decompress_program(None));

        let cmd = ["tar", use_prog.as_str(), "-tf", src];
        let output = run(work, &cmd)?;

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
        // tar --use-compress-program='zstd -d -q -c -T<N>' -xv <src> -C <dst>
        let mut cmd: Vec<String> = vec!["tar".into(), "-xv".into()];

        if opt.preserve_perm_timestamp {
            cmd.push("-p".into());
        }
        if opt.overwrite {
            cmd.push("--overwrite".into());
        }

        cmd.push(format!(
            "--use-compress-program={}",
            zstd_decompress_program(opt.threads)
        ));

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

fn zstd_decompress_program(threads: Option<usize>) -> String {
    let mut s = String::from("zstd -d -q -c");
    if let Some(n) = threads {
        s.push_str(&format!(" -T{n}"));
    }
    s
}
