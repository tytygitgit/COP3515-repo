use std::fs;
use std::io;

fn display_inventory(inventory: &Vec<(u32, String, String, bool)>) {
    println!("\nEquipment Inventory\n");

    for item in inventory {
        println!(
            "{}\t{}\t{}\t{}",
            item.0,
            item.1,
            item.2,
            if item.3 { "Available" } else { "Not Available" }
        );
    }

    println!();
}

fn find_equipment(inventory: &Vec<(u32, String, String, bool)>, search_id: u32) {
    for item in inventory {
        if item.0 == search_id {
            println!("\nEquipment Found\n");
            println!("ID:          {}", item.0);
            println!("Name:        {}", item.1);
            println!("Category:    {}", item.2);
            println!(
                "Status:      {}",
                if item.3 { "Available" } else { "Not Available" }
            );

            return;
        }
    }

    println!("\nEquipment Not Found");
}

fn rent_equipment(inventory: &mut Vec<(u32, String, String, bool)>, rental_id: u32) {
    for item in inventory.iter_mut() {
        if item.0 == rental_id {
            if item.3 {
                item.3 = false;

                println!("\nRental Successful");
                println!("{} has been rented.", item.1);
            } else {
                println!("\nEquipment Not Available");
                println!("{} is currently rented.", item.1);
            }

            return;
        }
    }

    println!("\nEquipment Not Found");
}

fn get_input(prompt: &str) -> String {
    let mut input = String::new();

    println!("{}", prompt);

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn main() {
    println!("------------------------------------------------");
    println!("University Equipment Rental System");
    println!("Version 3.0");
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

    let mut inventory: Vec<(u32, String, String, bool)> = Vec::new();

    for line in file_contents.lines() {
        if line.trim().is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split(',').collect();

        if parts.len() != 4 {
            println!("ERROR: Invalid equipment record");
            continue;
        }

        let equipment_id: u32 = match parts[0].trim().parse() {
            Ok(id) => id,

            Err(_) => {
                println!("ERROR: Invalid equipment record");
                continue;
            }
        };

        let equipment_name = parts[1].trim().to_string();
        let category = parts[2].trim().to_string();

        let available = match parts[3].trim() {
            "true" => true,
            "false" => false,

            _ => {
                println!("ERROR: Invalid equipment record");
                continue;
            }
        };

        inventory.push((equipment_id, equipment_name, category, available));
    }

    display_inventory(&inventory);

    loop {
        println!("Commands:");
        println!("SEARCH");
        println!("RENT");
        println!("DISPLAY");
        println!("EXIT");

        let command = get_input("Enter command:").to_uppercase();

        match command.as_str() {
            "SEARCH" => {
                let search_id: u32 = get_input("Enter Equipment ID:")
                    .parse()
                    .expect("Invalid ID");

                find_equipment(&inventory, search_id);
            }

            "RENT" => {
                let rental_id: u32 = get_input("Enter Equipment ID:")
                    .parse()
                    .expect("Invalid ID");

                rent_equipment(&mut inventory, rental_id);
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
