use std::{
    fs,
    io::{self, Error},
};

fn main() {
    let action = std::env::args()
        .nth(1)
        .expect("Please Provide an action to execute");
    let leetcode_task = std::env::args()
        .nth(2)
        .expect("Please Provide a valid path");

    println!("action: {:?}, path: {:?}", action, leetcode_task);
}

fn map_leet_task_to_path(leet_task: &str) {}

fn create_new_leet_problem(path: &str) -> Result<(), io::Error> {
    if fs::exists(path)? {
        return Err(io::Error::other("File already exists"));
    }
    Ok(())
}
