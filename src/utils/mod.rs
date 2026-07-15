use serde::{Deserialize, Serialize};
use std::process;

pub fn normalize_srting(value: &str) -> String {
    return value.trim().to_lowercase();
}

pub fn print_error_notification<T>(error: T) -> !
where
    T: std::fmt::Display,
{
    eprintln!("{error}");
    process::exit(1);
}

pub fn parse_string_to_number(value: &str) -> usize {
    match value.parse::<usize>() {
        Result::Ok(result) => return result,
        Result::Err(error) => print_error_notification(error),
    };
}

pub fn convert_string_to_struct<'a, T: Deserialize<'a>>(
    tasks_json: &'a str,
) -> serde_json::Result<Vec<T>> {
    let tasks: Vec<T> = serde_json::from_str(&tasks_json)?;
    return Result::Ok(tasks);
}

pub fn convert_struct_to_string<'a, T: Serialize>(tasks: &Vec<T>) -> serde_json::Result<String> {
    let tasks_json: String = serde_json::to_string_pretty(tasks)?;
    return Result::Ok(tasks_json);
}

pub fn check_whether_vec_empty<T>(array: Vec<T>) -> bool {
    return array.is_empty();
}