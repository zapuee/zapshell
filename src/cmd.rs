use crate::flags;

pub trait Command {
    fn exec(flags: &[flags::CommandFlags]) {
        println!("WIP");
    }
}

