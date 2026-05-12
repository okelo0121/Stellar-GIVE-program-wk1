use std::collections::HashMap;
use std::io::{self, Write};

fn main() {
    let mut bills: HashMap<String, f64> = HashMap::new();

    loop {
        show_menu();

        match read_input("Choose an option: ").as_str() {
            "1" => add_bill(&mut bills),
            "2" => view_bills(&bills),
            "3" => remove_bill(&mut bills),
            "4" => edit_bill(&mut bills),
            "5" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Please choose a valid option."),
        }
    }
}

fn show_menu() {
    println!();
    println!("Bill Manager");
    println!("1. Add bill");
    println!("2. View bills");
    println!("3. Remove bill");
    println!("4. Edit bill");
    println!("5. Exit");
}

fn add_bill(bills: &mut HashMap<String, f64>) {
    let name = read_input("Bill name: ");

    if name.is_empty() {
        println!("Bill name cannot be empty.");
        return;
    }

    let amount = match read_amount("Amount owed: ") {
        Some(amount) => amount,
        None => return,
    };

    bills.insert(name.clone(), amount);
    println!("Added bill: {name} - ${amount:.2}");
}

fn view_bills(bills: &HashMap<String, f64>) {
    if bills.is_empty() {
        println!("No bills saved yet.");
        return;
    }

    println!();
    println!("Existing bills:");

    let mut bill_list: Vec<(&String, &f64)> = bills.iter().collect();
    bill_list.sort_by(|left, right| left.0.to_lowercase().cmp(&right.0.to_lowercase()));

    for (name, amount) in bill_list {
        println!("- {name}: ${amount:.2}");
    }
}

fn remove_bill(bills: &mut HashMap<String, f64>) {
    if bills.is_empty() {
        println!("No bills to remove.");
        return;
    }

    view_bills(bills);
    let name = read_input("Enter bill name to remove, or type back: ");

    if is_back(&name) {
        println!("Going back.");
        return;
    }

    match bills.remove(&name) {
        Some(amount) => println!("Removed bill: {name} - ${amount:.2}"),
        None => println!("No bill named '{name}' was found."),
    }
}

fn edit_bill(bills: &mut HashMap<String, f64>) {
    if bills.is_empty() {
        println!("No bills to edit.");
        return;
    }

    view_bills(bills);
    let old_name = read_input("Enter bill name to edit, or type back: ");

    if is_back(&old_name) {
        println!("Going back.");
        return;
    }

    if !bills.contains_key(&old_name) {
        println!("No bill named '{old_name}' was found.");
        return;
    }

    println!("Press Enter to keep the current value, or type back to cancel.");

    let new_name = read_input("New bill name: ");
    if is_back(&new_name) {
        println!("Going back.");
        return;
    }

    let final_name = if new_name.is_empty() {
        old_name.clone()
    } else {
        new_name
    };

    let amount_input = read_input("New amount owed: ");
    if is_back(&amount_input) {
        println!("Going back.");
        return;
    }

    let current_amount = bills.get(&old_name).copied().unwrap_or(0.0);
    let final_amount = if amount_input.is_empty() {
        current_amount
    } else {
        match amount_input.parse::<f64>() {
            Ok(amount) if amount >= 0.0 => amount,
            _ => {
                println!("Please enter a valid amount.");
                return;
            }
        }
    };

    bills.remove(&old_name);
    bills.insert(final_name.clone(), final_amount);
    println!("Updated bill: {final_name} - ${final_amount:.2}");
}

fn read_amount(prompt: &str) -> Option<f64> {
    let input = read_input(prompt);

    match input.parse::<f64>() {
        Ok(amount) if amount >= 0.0 => Some(amount),
        _ => {
            println!("Please enter a valid amount.");
            None
        }
    }
}

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("Failed to flush output");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    input.trim().to_string()
}

fn is_back(input: &str) -> bool {
    input.eq_ignore_ascii_case("back")
}
