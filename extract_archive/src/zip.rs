use std::process::Command;
use crate::RunArgs;

pub fn extract(src: &str, dst: &str, _: RunArgs) {
    Command::new("unzip").args([src, "-d", dst]).status().ok();
}

pub fn compress(src: &str, dst: &str, _: RunArgs) {
    Command::new("zip").args(["-r", dst, src]).status().ok();
}
