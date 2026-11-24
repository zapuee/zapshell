use crate::flags;
use std::io::{self, Write};

pub fn exec(flags: &[flags::CommandFlags]) {
    print!("\x1b[2J\x1b[H");
    io::stdout().flush().unwrap();
}
