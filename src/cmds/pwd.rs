use crate::{CmdFlags, CmdParams};
use crate::cmd;
use std::env;

#[allow(non_camel_case_types)]
pub struct pwd {}

#[allow(unused_variables)]
impl cmd::Command for pwd {
    fn exec(&self, params: CmdParams, flags: CmdFlags) {
        let pwd = env::current_dir().expect("Failed to get current directory");
        println!("{}", pwd.display());
    }
    fn name(&self) -> &'static str { "pwd" }
    fn man(&self) -> &'static str { "
        pwd (Print working directory)
        this command displays the directory your shell is currently on
        directly to the output
    " }
}


