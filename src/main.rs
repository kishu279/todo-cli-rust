use std::fs::{read_to_string, OpenOptions};
use std::io;
use std::fs::File;
use std::io::prelude::*;
use std::path::Path;

enum UserChoice {
    Quit,
    Create,
    Read,
    Update,
    Delete,
    // Save
}

static LOREM_IPSUM: &str =
    "Lorem ipsum dolor sit amet, consectetur adipisicing elit, sed do eiusmod
tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim veniam,
quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea commodo
consequat. Duis aute irure dolor in reprehenderit in voluptate velit esse
cillum dolore eu fugiat nulla pariatur. Excepteur sint occaecat cupidatat non
proident, sunt in culpa qui officia deserunt mollit anim id est laborum.
";

// struct TodoType {
//     title: String,
//     description: String,    
//     done: bool, // false or true
// }

// struct UserTodos {
//     todos: HashMap<String, TodoType>
// }

// trait todo_operation {
//     fn todo_create(&self);
//     fn todo_update(&self);
//     fn todo_delete(&self);
//     fn todo_save(&self);
// }

// function for implementations
// impl todo_operation for UserTodos {
//     fn todo_create(&self) {
//         // do something
//     }
//     fn todo_delete(&self) {    
//         // do something
//     }
//     fn todo_save(&self) {
//         // do something
//     }
//     fn todo_update(&self) {
//         // do something
//     }
// }

fn get_user_command(input: &str) -> Option<UserChoice> {
    // this function check the user input choice string and returns Some to make done that operation
    match input.trim().to_lowercase().as_str() {
        "quit" => Some(UserChoice::Quit),
        "create" => Some(UserChoice::Create),
        "read" => Some(UserChoice::Read),
        "update" => Some(UserChoice::Update),
        "delete" => Some(UserChoice::Delete),
        // "save" => Some(UserChoice::Save),
        _ => None,
    }
}

// create the file of todo name.txt
fn create_file(file_name: &String) {
    // let path = Path::new(&format!("{}.txt", file_name));
    // let display = path.display();

    // let mut user_todo_data: HashMap<String, TodoType> = HashMap::new();

    // ### DEMO ###
    // lets add some data
    // 
    // let user_todo = TodoType {
    //     title: String::from("learn rust lifetimes"),
    //     description: String::from("read + learn the rust lifetimes and practise more on it"),
    //     done: false
    // };

    // // user data updated
    // user_todo_data.insert(String::from("todo-1"), user_todo);    

    // let mut file = match File::create(path) {
    //     Err(why) => panic!("could'nt create {}, {}", why, display),
    //     Ok(file) => file,
    // };


    // CANNOT SAVE THE HASH MAPPED DATA INTO THE FILE==
    // match file.write_all(user_todo_data) {
    //     Err(why) => panic!("couldn't write to {}: {}", display, why),
    //     Ok(_) => println!("Successfully wrote to {}", display),
    // }

    let formatted_string = format!("{}.txt", file_name.trim());

    // check for the file before creation

    let path = Path::new(&formatted_string);
    let display = path.display();

    let mut file = match File::create(&path) {
        Err(why) => panic!("Why {}", why),
        Ok(file) => file,
    };

    let buf_string = LOREM_IPSUM;
    // let buf_string = String::new();

    match file.write_all(buf_string.as_bytes()) {
        Err(why) => panic!("{}", why),
        Ok(_) => print!("succcfully create {}", display)
    }


}

fn update_file(file_name: &String) {
    // first check file is present
    // get the file content
    // save the file content

    // get the content
    // let mut content = get_content(file_name);
    let mut content = String::new();

    let formatted_string = format!("{}.txt", file_name.trim());
    let path = Path::new(&formatted_string);
    let display = path.display();


    // open the file in read/write mode
    if let Ok(mut file) = OpenOptions::new().read(true).open(path) {
        file.read_to_string(& mut content).expect("Failed to do so");
        println!("Current content {}", content);
    }

    println!("Enter new content to write:");
    let mut new_content = String::new();
    io::stdin().read_line(&mut new_content).expect("Error while getting user input");

    let mut file = match OpenOptions::new().write(true).truncate(true).open(&path) {
        Err(_) => OpenOptions::new().write(true).create(true).open(&path).expect("Failed to create file"),
        Ok(file) => file,
    };

    match file.write_all(new_content.as_bytes()) {
        Ok(_) => println!("{} contains:\n{}", path.display(), new_content),
        Err(why) => println!("Error: {}", why),
    }

}

fn get_content(file_name: &String) -> String {
    // get the content of the file before update
    let formatted_string = format!("{}.txt", file_name.trim());
    let path = Path::new(&formatted_string);
    let display = path.display();
    
    // read the file
    let content = match read_to_string(path) {
        Ok( content) => content,
        Err(why) => {
            println!("Error :- {}", why);
            return format!("Create the file first named {}", file_name);
        },
    };

    return content;
}

fn main() {
    // user choice    
    let mut user_input = String::new();
    // data
    // let mut user_todo_data: HashMap<String, TodoType> = HashMap::new();
    
    // DEMO 
    // purpose creating file and adding the data in the key value pair on the .json file
    // create_file(); 

    loop {
        user_input.clear();
        println!("Enter your choice \n1. create,\n2. read,\n3. update,\n4. delete,\n5. quit");
        io::stdin().read_line(&mut user_input).expect("Failed to get user input");

        match get_user_command(& user_input) {
            Some(command) => {
                match command {
                    UserChoice::Create => {
                        println!("Enter Todo Title");
                        let mut file_name = String::new();
                        io::stdin().read_line(& mut file_name).expect("failed to get user input");
                        
                        println!("Creating File .... {}.txt", file_name.trim());
                        
                        create_file(&file_name);
                    },
                    UserChoice::Update => {
                        // get the file name
                        // get the content
                        // change the content
                        println!("Enter Todo Title");
                        let mut file_name = String::new();
                        io::stdin().read_line(& mut file_name).expect("failed to get user input");

                        // call the function for updating
                        update_file(&file_name);


                    },
                    UserChoice::Delete => println!("Delete Todo"),
                    UserChoice::Read => println!("Read Todo"),
                    UserChoice::Quit => println!("Quitting"),
                    // UserChoice::Save => println!("Save Todo"),
                }
            },
            None => println!("Not Found!!!\nGet User Input from these fields"),
        }
    }

    
}


