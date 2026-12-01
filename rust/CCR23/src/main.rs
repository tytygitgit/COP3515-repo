use std::io;

struct Customer {
    customer_id: u32,
    customer_name: String,
    drivers_license: String,
}

struct Vehicle {
    vin: String,
    make: String,
    model: String,
    daily_rate: f64,
}

struct Rental {
    agreement_number: String,
    rental_days: u32,
}

struct RentalRecord {
    customer: Customer,
    vehicle: Vehicle,
    rental: Rental,
}

fn get_input(prompt: &str) -> String {
    let mut input = String::new();

    println!("{}", prompt);

    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn print_summary(
    record: &RentalRecord,
    current_date: &str,
    discount_percent: f64,
    tax_percent: f64,
    subtotal: f64,
    tax_amount: f64,
    estimated_cost: f64,
) {
    println!("----------------------------------------");
    println!("Premier Vehicle Rentals Rental Summary");
    println!("----------------------------------------");

    println!("Date: {}", current_date);

    println!("\nCustomer Information");
    println!("Customer ID       : {}", record.customer.customer_id);
    println!("Customer Name     : {}", record.customer.customer_name);
    println!("Driver License    : {}", record.customer.drivers_license);

    println!("----------------------------------------");

    println!("Vehicle Information");
    println!("VIN               : {}", record.vehicle.vin);
    println!("Make              : {}", record.vehicle.make);
    println!("Model             : {}", record.vehicle.model);
    println!("Daily Rate        : ${:.2}", record.vehicle.daily_rate);

    println!("----------------------------------------");

    println!("Rental Information");
    println!("Agreement Number  : {}", record.rental.agreement_number);
    println!("Rental Days       : {}", record.rental.rental_days);

    println!("----------------------------------------");

    println!("Charges");
    println!("Discount Percent  : {:.2}%", discount_percent);
    println!("Tax Percent       : {:.2}%", tax_percent);
    println!("Subtotal          : ${:.2}", subtotal);
    println!("Tax Amount        : ${:.2}", tax_amount);
    println!("Estimated Cost    : ${:.2}", estimated_cost);

    println!("----------------------------------------");
    println!("Rental processed successfully.");
}

fn main() {
    println!("Premier Vehicle Rentals");

    let current_date = get_input("Current Date (MM/DD/YYYY):");

    let customer = Customer {
        customer_id: get_input("Customer ID:").parse().expect("Invalid ID"),

        customer_name: get_input("Customer Name:"),

        drivers_license: get_input("Driver License:"),
    };

    let vehicle = Vehicle {
        vin: get_input("VIN:"),

        make: get_input("Make:"),

        model: get_input("Model:"),

        daily_rate: get_input("Daily Rate:").parse().expect("Invalid rate"),
    };

    let rental_days: u32 = loop {
        let days: u32 = get_input("Rental Days:").parse().expect("Invalid number");

        if days > 0 {
            break days;
        }

        println!("Error: Rental days cannot be zero.");
    };

    let rental = Rental {
        agreement_number: get_input("Agreement Number:"),
        rental_days,
    };

    let discount_percent: f64 = get_input("Discount Percent:")
        .parse()
        .expect("Invalid discount");

    let tax_percent: f64 = get_input("Tax Percent:").parse().expect("Invalid tax");

    let discount_amount = vehicle.daily_rate * (discount_percent / 100.0);

    let discounted_rate = vehicle.daily_rate - discount_amount;

    let subtotal = discounted_rate * rental.rental_days as f64;

    let tax_amount = subtotal * (tax_percent / 100.0);

    let estimated_cost = subtotal + tax_amount;

    let record = RentalRecord {
        customer,
        vehicle,
        rental,
    };

    print_summary(
        &record,
        &current_date,
        discount_percent,
        tax_percent,
        subtotal,
        tax_amount,
        estimated_cost,
    );
}
