use std::fs;
use std::io;

struct Equipment {
    id: i32,
    name: String,
    category: String,
    available: bool,
}

impl Equipment {
    fn display(&self) {
        println!("ID: {}", self.id);
        println!("Name: {}", self.name);
        println!("Category: {}", self.category);
        println!("Available: {}", if self.available { "Yes" } else { "No" });
        println!();
    }

    fn rent(&mut self) {
        if self.available {
            self.available = false;
            println!("{} rented.", self.name);
        } else {
            println!("{} is already rented.", self.name);
        }
    }

    fn return_item(&mut self) {
        if self.available {
            println!("{} is already available.", self.name);
        } else {
            self.available = true;
            println!("{} returned.", self.name);
        }
    }
}

fn get_input(prompt: &str) -> String {
    let mut input = String::new();

    println!("{}", prompt);

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn display_inventory(inventory: &Vec<Equipment>) {
    println!("\nEquipment Inventory\n");

    for item in inventory {
        item.display();
    }
}

fn find_equipment(inventory: &Vec<Equipment>, search_id: i32) {
    for item in inventory {
        if item.id == search_id {
            println!("\nEquipment Found\n");
            item.display();
            return;
        }
    }

    println!("\nEquipment Not Found");
}

fn rent_equipment(inventory: &mut Vec<Equipment>, rental_id: i32) {
    for item in inventory.iter_mut() {
        if item.id == rental_id {
            item.rent();
            return;
        }
    }

    println!("Equipment Not Found");
}

fn return_equipment(inventory: &mut Vec<Equipment>, return_id: i32) {
    for item in inventory.iter_mut() {
        if item.id == return_id {
            item.return_item();
            return;
        }
    }

    println!("Equipment Not Found");
}

fn main() {
    println!("------------------------------------------------");
    println!("University Equipment Rental System");
    println!("Version 4.0");
    println!("------------------------------------------------");

    let file_contents = match fs::read_to_string("equipment.txt") {
        Ok(contents) => contents,

        Err(_) => {
            println!("ERROR");
            println!("Unable to open equipment.txt");
            println!("Please verify that the file exists.");
            return;
        }
    };

    let mut inventory: Vec<Equipment> = Vec::new();

    for line in file_contents.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() != 4 {
            println!("ERROR: Invalid equipment record");
            continue;
        }

        let id: i32 = match parts[0].trim().parse() {
            Ok(id) => id,

            Err(_) => {
                println!("ERROR: Invalid equipment record");
                continue;
            }
        };

        let available = match parts[3].trim() {
            "true" => true,
            "false" => false,

            _ => {
                println!("ERROR: Invalid equipment record");
                continue;
            }
        };

        let equipment = Equipment {
            id,
            name: parts[1].trim().to_string(),
            category: parts[2].trim().to_string(),
            available,
        };

        inventory.push(equipment);
    }

    display_inventory(&inventory);

    loop {
        println!("Commands:");
        println!("SEARCH");
        println!("RENT");
        println!("RETURN");
        println!("DISPLAY");
        println!("EXIT");

        let command = get_input("Enter command:").to_uppercase();

        match command.as_str() {
            "SEARCH" => {
                let search_id: i32 = get_input("Enter Equipment ID:")
                    .parse()
                    .expect("Invalid ID");

                find_equipment(&inventory, search_id);
            }

            "RENT" => {
                let rental_id: i32 = get_input("Enter Equipment ID:")
                    .parse()
                    .expect("Invalid ID");

                rent_equipment(&mut inventory, rental_id);
            }

            "RETURN" => {
                let return_id: i32 = get_input("Enter Equipment ID:")
                    .parse()
                    .expect("Invalid ID");

                return_equipment(&mut inventory, return_id);
            }

            "DISPLAY" => {
                display_inventory(&inventory);
            }

            "EXIT" => {
                println!("Program terminated.");
                break;
            }

            _ => {
                println!("Invalid command.");
            }
        }
    }
}
