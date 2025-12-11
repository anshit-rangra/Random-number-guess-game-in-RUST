use std::io;
use rand::Rng;
use std::cmp::Ordering;

fn main() {
    
    println!("Guess a number = ");

    // getting a random number using rand::rng() function
    let random: u32 = rand::rng().random_range(1..=100);

    loop {

    // Declare a variable of type string
    let mut guess = String::new();

    // taking input using io library stdin() function .read_line() method and &mut giving permission to mutate, and guess stand for the variable append to guess variable. .expect() for crash error
    io::stdin().read_line(&mut guess).expect("Machine error, crash occur");

    // after getting a number input , let's change the guess in number from string;

    // expect will crash our code , so we can use match here, to check the result is OK or ERROR
    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid input Enter valid input = ");
            continue;
        },
    };

    // now let's compare the guess variable with random number.
    // the match is like switch case 
    match guess.cmp(&random) {
        Ordering::Equal => {
            println!("You won");
            break;
        },
        Ordering::Greater => {
            println!("Guess a smaller number = ");
        },
        Ordering::Less => {
            println!("Guess a greater number = ");
        }
    }
    }

}
