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

fn validate_id(id: usize, todo_list: &Vec<Todo>) -> bool {
    if id > 0 && id <= todo_list.len() {
        return true;
    }

    false
}

// validate user input against pre defined menu options
fn validate_input(choice: &Vec<&str>) -> bool {
    let mut result: bool = false;
    let options: Vec<String> = vec![
        String::from("new"),
        String::from("list"),
        String::from("add"),
        String::from("remove"),
        String::from("done"),
        String::from("clear"),
        String::from("save"),
        String::from("load"),
        String::from("exit"),
    ];
    if options.contains(&choice[0].to_string()) {
        result = true
    };

    result
}

// add ToDo item to list

fn add(choice: Vec<&str>, todo_list: &mut Vec<Todo>) {
    let mut item_description = String::new();
    for i in 1..choice.len() {
        if i == 1 {
            item_description.push_str(choice[i])
        } else {
            item_description.push(' ');
            item_description.push_str(choice[i]);
        }
    }

    let todo: Todo = Todo {
        id: todo_list.len() as u32 + 1,
        description: item_description,
        completed: false,
    };

    todo_list.push(todo);
    println!("Item added to list\n");
}

// remove ToDo item from list
fn remove(id: usize, todo_list: &mut Vec<Todo>) {
    if validate_id(id, &todo_list) {
        todo_list.remove(id - 1);
    }
}

// change status on ToDo item
// FIX: Make it so that we can toggle status
fn complete_todo(id: usize, todo_list: &mut Vec<Todo>) {
    if validate_id(id, &todo_list) {
        todo_list[id - 1].completed = true;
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
    // FIX: use loop instead
    while run_app {
        // FIX: starting with a default list, fix so that we can choose
        let mut todo_list: Vec<Todo> = Vec::new();
        menu_handler();
        let choice: String = get_input();
        let choice: Vec<&str> = choice.split_whitespace().collect();
        if validate_input(&choice) {
            if choice[0] == "exit" {
                run_app = false
            } else if choice[0] == "add" {
                if choice.len() > 1 {
                    add(choice, &mut todo_list)
                } else {
                    println!("No description supplied, cancelling\n");
                }
            } else if choice[0] == "list" {
                print_list(&todo_list);
            }
        }
    }
}
