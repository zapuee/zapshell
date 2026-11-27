use crate::{CmdFlags, CmdParams};

#[allow(unused_variables)]
pub trait Command {
    fn name(&self) -> &'static str;
    fn man(&self) -> &'static str;
    fn exec(&self, params: CmdParams, flags: CmdFlags) {
        println!("WIP");
    }
}

