use crate::flags;
use std::env;

pub const MAN: &str = "
    pwd (Print working directory)
    this command displays the directory your shell is currently on
    directly to the output
";

pub fn exec(flags: &[flags::CommandFlags]) {
    let pwd = env::current_dir().expect("Failed to get current directory");
    println!("{}", pwd.display());
}
