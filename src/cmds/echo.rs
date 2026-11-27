use crate::{CmdFlags, CmdParams};
use crate::cmd;

#[allow(non_camel_case_types)]
pub struct echo {}

#[allow(unused_variables)]
impl cmd::Command for echo {
    fn exec(&self, params: CmdParams, flags: CmdFlags) {
        let full = params.clone().join(" ");
        println!("{}", full);
    }
    fn name(&self) -> &'static str { "echo" }
    fn man(&self) -> &'static str { "
        echo 
        outputs exactly what you input
    " }
}
