use crate::{CmdFlags, CmdParams};
use std::fs;
use crate::cmd;

#[allow(non_camel_case_types)]
pub struct ls {}

#[allow(unused_variables)]
impl cmd::Command for ls {
    fn exec(&self, params: CmdParams, flags: CmdFlags) {
        let entries = fs::read_dir(".").expect("Failed to read directory");

        for entry in entries {
            let entry = entry.expect("Failed to read entry");
            println!("{}", entry.file_name().to_string_lossy());
        }
    }
    fn name(&self) -> &'static str { "ls" }
    fn man(&self) -> &'static str { "
        ls (list stuff lol idk name)
        lists all files and directories within your working directory
    " }
}
