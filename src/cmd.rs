use crate::flags;

trait Command {
    fn exec(flags: &[flags::CommandFlags]) {
        println!("WIP");
    }
}

