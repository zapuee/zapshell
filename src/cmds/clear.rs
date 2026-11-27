use crate::{CmdFlags, CmdParams};
use std::io::{self, Write};
use crate::cmd;

#[allow(non_camel_case_types)]
pub struct clear {}

#[allow(unused_variables)]
impl cmd::Command for clear {
    fn exec(&self, params: CmdParams, flags: CmdFlags) {
        print!("\x1b[2J\x1b[H");
        io::stdout().flush().unwrap();
    }
    fn name(&self) -> &'static str { "clear" }
    fn man(&self) -> &'static str { "
        clear 
        clears the output in your terminal emulator
    " }
}

