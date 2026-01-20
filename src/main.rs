use std::env::SplitPaths;
use std::fs;
use std::io;

struct Todo {
    id: u32,
    description: String,
    completed: bool,
}

fn menu_handler() -> String {
    println!("Welcome to the ToDo app! Please select an action below: ");
    println!("[new <name>] Create new ToDo List");
    println!("[list] List all items in current List");
    println!("[add <description>] Add ToDo item to current List");
    println!("[remove <id>] Remove ToDo item from current List");
    println!("[done <id>] Mark Todo item in current List as complete");
    println!("[clear] Remove all completed items from current list");
    println!("[save] Save current List to file");
    println!("[load] Load another List");

    println!("Please enter a command: ");

    let mut choice = String::new();

    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read input");

    choice
}

fn main() {
    // TODO: display welcome and first print of menu
    // TODO: create todo item
    // TODO: create list
    // TODO: write list to file
    // TODO: read list from file
    // TODO: modify todo item
    // TODO: modify list
    // TODO: clear list and save on exit
    // TODO: allow for multiple lists

    let mut run_app = true;

    while run_app {
        println!("{}", menu_handler());
        run_app = false;
    }
}
