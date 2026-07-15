use crate::utils::print_error_notification;
use std::fs::{self, File};
use std::io;
use std::path::Path;

pub const FOLDER_PATH: &str = "src/assets";
pub const FILE_PATH: &str = "src/assets/tasks.json";

fn io_operation<T>(operation: Result<T, io::Error>) -> io::Result<()> {
    match operation {
        Result::Ok(_) => return Result::Ok(()),
        Result::Err(error) => print_error_notification(error),
    }
}

pub fn check_files_whether_exist(folder_path: &str, file_path: &str) -> (bool, bool) {
    let folder: &Path = Path::new(folder_path);
    let file: &Path = Path::new(file_path);

    return (folder.is_dir(), file.is_file());
}

pub fn create_file(path: &str, is_folder: bool) -> io::Result<()> {
    if is_folder == true {
        return io_operation(fs::create_dir(path));
    } else if is_folder == false {
        return io_operation(File::create(path));
    }

    return Result::Ok(());
}

pub fn read_file(path: &str) -> io::Result<String> {
    match fs::read_to_string(path) {
        Result::Ok(content) => return Result::Ok(content),
        Result::Err(error) => print_error_notification(error),
    }
}

pub fn write_file(path: &str, contents: &str) -> io::Result<()> {
    return io_operation(fs::write(path, contents));
}
