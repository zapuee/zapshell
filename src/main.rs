mod cmds;
mod flags;
mod cmd;
use std::{io};

use crate::cmds::pwd;

const CMDS: [dyn cmd::Command; 1] = [
    pwd::pwd,
    // ("ls", cmds::ls::exec),
    // ("pwd", cmds::pwd::exec),
    // ("clear", cmds::clear::exec)
];

fn main() {
    'main: loop {
        println!("");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        if input.trim() == "exit" { break; }
        for (name, exec) in CMDS {
            if name == input.trim() {
                exec(&[]);
                continue 'main;
            }
        }
        println!("{}: command not found", input.trim());
    }
}
