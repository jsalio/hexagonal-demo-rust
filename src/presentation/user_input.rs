use std::io::{Write, stdout};

pub fn capture_user_input() -> String {
    stdout().flush().expect("Failed to flush stdout");
    let mut user_input = String::new();
    std::io::stdin()
        .read_line(&mut user_input)
        .expect("Failed to read line");
    user_input.trim().to_string()
}
