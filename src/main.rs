use std::io;

enum UserChoice {
    Quit,
    Create,
    Read,
    Update,
    Delete,
}

fn main() {

    let mut user_input = String::new();

    loop {
        user_input.clear();
        println!("Enter your choice \n1. create,\n2. read,\n3. update,\n4. delete,\n5. quit");
        io::stdin().read_line(&mut user_input).expect("Failed to get user input");

        match get_user_command(& user_input) {
            Some(command) => {
                match command {
                    UserChoice::Create => println!("Creating file"),
                    UserChoice::Update => println!("update file"),
                    UserChoice::Delete => println!("delete file"),
                    UserChoice::Read => println!("read file"),
                    UserChoice::Quit => println!("quit file"),
                }
            },
            None => println!("Not Found!!!\nGet User Input from these fields"),
        }

        
    }

    
}

fn get_user_command(input: &str) -> Option<UserChoice> {

    println!("{}", input);
    match input.trim().to_lowercase().as_str() {
        "quit" => Some(UserChoice::Quit),
        "create" => Some(UserChoice::Create),
        "read" => Some(UserChoice::Read),
        "update" => Some(UserChoice::Update),
        "delete" => Some(UserChoice::Delete),
        _ => None,
    }
}
