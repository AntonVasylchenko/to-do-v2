use crate::utils::{normalize_srting, print_error_notification};
use std::io;

pub fn get_io_value() -> String {
    let mut value = String::new();
    let input = io::stdin().read_line(&mut value);

    match input {
        Result::Ok(_) => return normalize_srting(&value),
        Result::Err(error) => print_error_notification(error),
    }
}
