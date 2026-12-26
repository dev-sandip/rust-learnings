use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct User {
    id: u32,
    name: String,
    email: String,
    age: u8,
    active: bool,
    role: String,
}

fn main() {
    let json_data = match std::fs::read_to_string("try.json") {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            return;
        }
    };

    let users: Vec<User> = match serde_json::from_str(&json_data) {
        Ok(data) => data,
        Err(e) => {
            eprintln!("Error parsing JSON: {}", e);
            return;
        }
    };

    for user in users {
        println!("ID: {}", user.id);
        println!("Name: {}", user.name);
        println!("Email: {}", user.email);
        println!("Age: {}", user.age);
        println!("Active: {}", user.active);
        println!("Roles: {:?}", user.role);
        println!("-------------------------");
    }
}
