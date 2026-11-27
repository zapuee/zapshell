mod cmds;
mod flags;
mod cmd;
mod common;
use std::{io};

const CMDS: [&dyn cmd::Command; 4] = [
    &cmds::pwd::pwd {},
    &cmds::ls::ls {},
    &cmds::clear::clear {},
    &cmds::echo::echo {}
];

pub type CmdFlags = Box<[String]>;
pub type CmdParams = Box<[String]>;
pub type CmdName = String;

fn extract_input(original: &str) -> (CmdFlags, CmdParams, CmdName) {
    let mut flags = Vec::new();
    let mut params = Vec::new();
    let mut iterator = original.split_whitespace();
    let cmd_name = iterator.next(); // skip first iteration because thats the calling command
    
    for slice in iterator {
        if slice.starts_with("--") {
            flags.push(slice.strip_prefix("--")
                .unwrap()
                .to_string());
        } else {
            params.push(slice.to_string());
        }
    }
    (
        flags.into_boxed_slice(),
        params.into_boxed_slice(),
        cmd_name.unwrap_or_default().to_string()
    )
}

fn main() {
    'main: loop {
        println!("");
        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        let input = input.trim();
        if input == "exit" { break; }

        let (flags, params, cmd_name) = extract_input(input);
        for this_cmd in CMDS {
            if this_cmd.name() == cmd_name {
                this_cmd.exec(params, flags);
                continue 'main;
            }
        }
        println!("{}: command not found", input);
    }
}
