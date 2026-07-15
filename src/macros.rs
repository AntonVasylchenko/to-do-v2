#[macro_export]
macro_rules! continue_if_empty {
    ($val:expr) => {
        if ($val).is_empty() {
            println!("List is empty");
            continue;
        }
    };
}

#[macro_export]
macro_rules! show_list {
    ($val:expr) => {
        for item in ($val).iter() {
            println!("{} {}", format!("[{}]", item.id), item.title);
        }
    };
}
