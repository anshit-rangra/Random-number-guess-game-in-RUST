use std::io;

fn main() {
    let mut units = String::new();
    let mut amount: i32 = 0;
    
    println!("Enter the units = ");
    io::stdin().read_line(&mut units).expect("Machine error");
    let mut units: i32 = match units.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid input !");
            return;
        }
    };

    if units > 100 {
        amount += (units - 100) * 50;
        units = 100;
    }

    if units > 75 {
        amount += (units - 75) * 40;
        units = 75;
    }

    if units > 50 {
        amount += (units - 50) * 30;
        units = 50;
    }

    amount += units * 20;

    println!("I calculated your bill and your bill according to your units is = {amount}");

}