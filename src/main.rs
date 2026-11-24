mod cmds;
mod flags;
mod cmd;
use std::{io};

const CMDS: [(&str, fn(&[flags::CommandFlags])); 3] = [
    ("ls", cmds::ls::exec),
    ("pwd", cmds::pwd::exec),
    ("clear", cmds::clear::exec)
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
