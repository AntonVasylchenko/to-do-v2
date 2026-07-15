use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicUsize, Ordering};
use to_do_v2::{
    continue_if_empty, file, io_input, show_list,
    utils::{self, print_error_notification},
};

#[derive(Debug, Deserialize, Serialize)]
#[allow(unused)]
struct ToDoItem {
    id: usize,
    title: String,
    completed: bool,
}

impl ToDoItem {
    fn new(id: usize, title: String) -> Self {
        return Self {
            id,
            title,
            completed: false,
        };
    }
}

#[derive(Debug)]
struct ToDoList {
    list: Vec<ToDoItem>,
}

impl ToDoList {
    fn new() -> Self {
        return Self { list: Vec::new() };
    }

    fn add(self: &mut Self, item: ToDoItem) -> () {
        self.list.push(item);
    }

    fn remove(self: &mut Self, id: usize) {
        self.list.retain(|item| item.id != id);
        println!("Item was removed");
    }
}

#[derive(Debug)]
struct CustomError {
    notification: String,
}

impl std::fmt::Display for CustomError {
    fn fmt(self: &Self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.notification)
    }
}

impl std::error::Error for CustomError {}

fn main() {
    let mut global_count: usize = 0;

    let (is_folder, is_file) = file::check_files_whether_exist(file::FOLDER_PATH, file::FILE_PATH);

    if is_folder == false {
        let _ = file::create_file(file::FOLDER_PATH, true);
    }

    if is_file == false {
        let _ = file::create_file(file::FILE_PATH, false);
    }

    let saved_items = file::read_file(file::FILE_PATH).unwrap_or(String::from("[]"));
    let saved_items =
        utils::convert_string_to_struct(&saved_items).unwrap_or(Vec::<ToDoItem>::new());

    let mut to_do_list: ToDoList = ToDoList::new();

    for (index, item) in saved_items.into_iter().enumerate() {
        to_do_list.add(item);
        global_count = index + 1;
    }

    let counter: AtomicUsize = AtomicUsize::new(global_count);

    loop {
        println!(
            "Select command:\n\n{}\n{}\n{}\n{}\n{}",
            "[1] Add", "[2] Remove", "[3] Edit", "[4] View", "[5] Exit"
        );

        let selected_option_menu: String = io_input::get_io_value();
        let selected_option_menu: usize = utils::parse_string_to_number(&selected_option_menu);

        match selected_option_menu {
            1 => {
                println!("Enter a new title for your task");
                let title: String = io_input::get_io_value();

                counter.fetch_add(1, Ordering::Relaxed);
                let id: usize = counter.load(Ordering::Relaxed);

                let todo_item = ToDoItem::new(id, title);
                to_do_list.add(todo_item);
            }
            2 => {
                continue_if_empty!(&to_do_list.list);
                println!("Select index of task");
                show_list!(&to_do_list.list);

                let index: String = io_input::get_io_value();
                let index: usize = utils::parse_string_to_number(&index);
                let founded_task: Option<&ToDoItem> =
                    to_do_list.list.iter().find(|task| task.id == index);

                if let Some(value) = founded_task {
                    to_do_list.remove(value.id);
                } else {
                    print_error_notification(CustomError {
                        notification: "Task not found".to_string(),
                    });
                }
            }
            3 => {
                continue_if_empty!(&to_do_list.list);
                println!("Select index of task");
                show_list!(&to_do_list.list);

                let index: String = io_input::get_io_value();
                let index: usize = utils::parse_string_to_number(&index);
                let founded_task: Option<&mut ToDoItem> =
                    to_do_list.list.iter_mut().find(|task| task.id == index);

                if let Some(value) = founded_task {
                    println!("{}", "Select a new task name");
                    let new_title: String = io_input::get_io_value();

                    println!("{}", "Is your task completed?");
                    let is_completed: bool =
                        io_input::get_io_value().parse::<bool>().unwrap_or(false);

                    value.title = new_title;
                    value.completed = is_completed;
                } else {
                    print_error_notification(CustomError {
                        notification: "Task not found".to_string(),
                    });
                }
            }
            4 => {
                continue_if_empty!(&to_do_list.list);
                println!("Your list of tasks");

                for item in to_do_list.list.iter() {
                    println!("======");
                    println!("Task name is: {}", item.title);
                    println!("Task is completed: {}", item.completed);
                    println!("======\n");
                }
            }
            _ => {
                println!("Exit command");
                break;
            }
        }

        let serialized_tasks: String = match utils::convert_struct_to_string(&to_do_list.list) {
            Result::Ok(value) => value,
            Result::Err(error) => print_error_notification(error),
        };

        match file::write_file(file::FILE_PATH, &serialized_tasks) {
            Result::Ok(_) => {
                if [1, 2, 3].contains(&selected_option_menu) {
                    println!("The file was saved")
                }
            }
            Result::Err(error) => print_error_notification(error),
        }
    }
}
