use crate::flags;
use std::fs;

pub fn exec(flags: &[flags::CommandFlags]) {
    let entries = fs::read_dir(".").expect("Failed to read directory");
    
    for entry in entries {
        let entry = entry.expect("Failed to read entry");
        println!("{}", entry.file_name().to_string_lossy());
    }

}
