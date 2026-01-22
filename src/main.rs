use std::fs;
use std::io;

// ToDo struct, defines ToDo items
struct Todo {
    id: u32,
    description: String,
    completed: bool,
}

// print menu
fn menu_handler() {
    println!("Welcome to the ToDo app! Please select an action below: ");
    println!("[new <name>] Create new ToDo List");
    println!("[list] List all items in current List");
    println!("[add <description>] Add ToDo item to current List");
    println!("[remove <id>] Remove ToDo item from current List");
    println!("[done <id>] Mark Todo item in current List as complete");
    println!("[clear] Remove all completed items from current list");
    println!("[save] Save current List to file");
    println!("[load] Load List");
    println!("[exit] Exit the app\n");
    println!("Please enter a command: ");
}

// get input from user and return it as a string
fn get_input() -> String {
    let mut choice = String::new();

    io::stdin()
        .read_line(&mut choice)
        .expect("Failed to read input");

    choice
}

// validate id against ids in list
fn validate_id(id: usize, todo_list: &Vec<Todo>) -> bool {
    id > 0 && id <= todo_list.len()
}

// add ToDo item to list
fn add(choice: Vec<&str>, todo_list: &mut Vec<Todo>) {
    let item_description = choice[1..].join(" ");

    let todo: Todo = Todo {
        id: todo_list.len() as u32 + 1,
        description: item_description,
        completed: false,
    };

    todo_list.push(todo);
    println!("Item added to list\n");
}

// remove ToDo item from list
fn remove(id: &str, todo_list: &mut Vec<Todo>) {
    let id: usize = id.parse().unwrap();
    if validate_id(id, &todo_list) {
        todo_list.remove(id - 1);
        println!("Item removed\n");
    } else {
        println!("Invalid index, operation cancelled\n");
    }
}

// change status on ToDo item
fn change_status(id: &str, todo_list: &mut Vec<Todo>) {
    // FIX: deal with panic
    let id: usize = id.parse().unwrap();
    if validate_id(id, &todo_list) {
        todo_list[id - 1].completed = !todo_list[id - 1].completed;
        println!("Status changed\n");
    } else {
        println!("Invalid index, operation cancelled\n");
    }
}

// print list items
fn print_list(todo_list: &Vec<Todo>) {
    if !todo_list.is_empty() {
        println!("ID    Description     Status");
        println!("----------------------------");
        for item in todo_list.iter() {
            println!(
                "{}     {}            {}",
                item.id, item.description, item.completed
            );
        }
    } else {
        println!("List is empty!");
    }
    println!();
}

fn main() {
    // TODO: display welcome and first print of menu DONE
    // TODO: create todo item and add to current List DONE
    // TODO: create list
    // TODO: print list DONE
    // TODO: write list to file
    // TODO: read list from file
    // TODO: modify todo item DONE
    // TODO: modify list DONE
    // TODO: clear list and save on exit
    // TODO: allow for multiple lists
    // TODO: validate item ID DONE
    // TODO: validate user input DONE
    // TODO: update ids after removal

    let mut run_app = true;
    let mut todo_list: Vec<Todo> = Vec::new();

    // FIX: use loop instead
    while run_app {
        // FIX: starting with a default list, fix so that we can choose
        menu_handler();
        let choice: String = get_input();
        let choice: Vec<&str> = choice.split_whitespace().collect();

        let command = choice.get(0).copied().unwrap_or("");

        match command {
            "exit" => run_app = false,
            "add" => {
                if choice.len() > 1 {
                    add(choice, &mut todo_list)
                } else {
                    println!("No description supplied, operation cancelled\n")
                }
            }
            "list" => print_list(&todo_list),
            "change" => change_status(choice[1], &mut todo_list),
            _ => println!("Invalid input\n"),
        }
    }
}
