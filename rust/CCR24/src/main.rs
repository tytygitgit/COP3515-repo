use std::io;

#[derive(Debug)]
enum ReservationStatus {
    Reserved,
    CheckedIn,
    CheckedOut,
    Cancelled,
}

impl std::fmt::Display for ReservationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ReservationStatus::Reserved => {
                write!(f, "Reserved")
            }
            ReservationStatus::CheckedIn => {
                write!(f, "Checked In")
            }
            ReservationStatus::CheckedOut => {
                write!(f, "Checked Out")
            }
            ReservationStatus::Cancelled => {
                write!(f, "Cancelled")
            }
        }
    }
}

struct Reservation {
    reservation_number: String,
    guest_name: String,
    room_number: String,
    reservation_date: String,
    status: ReservationStatus,
}

fn get_input(prompt: &str) -> String {
    let mut input = String::new();

    println!("{}", prompt);

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn is_valid_room(room: &str) -> bool {
    if room.len() < 2 {
        return false;
    }

    let floor = room.chars().next().unwrap();

    if floor != 'A' && floor != 'B' && floor != 'C' && floor != 'D' {
        return false;
    }

    let room_number = &room[1..];

    match room_number.parse::<u32>() {
        Ok(num) => num >= 1 && num <= 25,
        Err(_) => false,
    }
}

fn display_reservation(reservation: &Reservation) {
    println!("\n----------------------------------------");
    println!("Seaside Resort & Conference Center");
    println!("Reservation Summary Version 1.0");
    println!("----------------------------------------");

    println!("Reservation Number : {}", reservation.reservation_number);

    println!("Guest Name         : {}", reservation.guest_name);

    println!("Room Number        : {}", reservation.room_number);

    println!("Reservation Date   : {}", reservation.reservation_date);

    println!("Current Status     : {}", reservation.status);
}

fn main() {
    let reservation_number = get_input("Enter reservation number:");

    let guest_name = get_input("Enter guest name:");

    let room_number;

    loop {
        let room = get_input("Enter room number (A1-D25):");

        if is_valid_room(&room) {
            room_number = room;
            break;
        } else {
            println!("ERROR: Invalid room number format.");
        }
    }

    let reservation_date = get_input("Enter reservation date:");

    let mut reservation = Reservation {
        reservation_number,
        guest_name,
        room_number,
        reservation_date,
        status: ReservationStatus::Reserved,
    };

    println!("\nReservation created successfully.");

    loop {
        println!("\nCurrent Status: {}", reservation.status);

        println!("\n===== Reservation Menu =====");
        println!("1. Check In");
        println!("2. Cancel Reservation");
        println!("3. Change Room");
        println!("4. Display Reservation");
        println!("5. Exit");

        let choice = get_input("Enter choice:");

        match choice.trim() {
            "1" => match reservation.status {
                ReservationStatus::CheckedIn => {
                    println!("ERROR: Guest is already checked in.");
                }

                _ => {
                    reservation.status = ReservationStatus::CheckedIn;

                    println!("Reservation updated successfully.");
                }
            },

            "2" => {
                reservation.status = ReservationStatus::Cancelled;

                println!("Reservation updated successfully.");
            }

            "3" => loop {
                let room = get_input("Enter new room number (A1-D25):");

                if is_valid_room(&room) {
                    reservation.room_number = room;

                    println!("Room updated successfully.");

                    break;
                } else {
                    println!("ERROR: Invalid room number format.");
                }
            },

            "4" => {
                display_reservation(&reservation);
            }

            "5" => {
                println!("Program ended.");
                break;
            }

            _ => {
                println!("ERROR: Invalid menu option.");
            }
        }
    }
}
