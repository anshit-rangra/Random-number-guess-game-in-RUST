use std::io;
use rand::Rng;


fn main() {
    // declaration
    let random = generate_random_number();
    let options : [&str; 3] = ["Stone", "Paper", "Secissor"];
    let mut input = String::new();

    // Taking input from user
    println!("Let's play a game");
    println!("Enter 0 for Stone , 1 for Paper , 2 for Secissor = ");
    io::stdin().read_line(&mut input).expect("Machine error");

    // shadowing 
    let input: usize = match input.trim().parse() {
        Ok(num) => {
            if num == 0 || num == 1 || num == 2 {
                num
            } else {
                println!("Invalid input");
                return;
            }
        },
        Err(_) => {
            println!("Invalid input");
            return;
        }
    };

    let ans = check_winner(input, random, options);

  match ans {
    true => println!(
        "You win the game because you chose {} and computer chose {}", 
        options[input], options[random]
    ),
    false => println!(
        "You lose the game because you chose {} and computer chose {}", 
        options[input], options[random]
    ),
}

   

}

fn generate_random_number() -> usize {
    rand::rng().random_range(0..=2)
}

fn check_winner (input: usize, random: usize, options:[&str;3]) -> bool {
    //  ["Stone", "Paper", "Secissor"]
    
    if options[input] == options[0] && options[random] == options[2] {
        true
    } 

    else if options[input] == options[1] && options[random] == options[0] {
        true
    }

    else if options[input] == options[2] && options[random] == options[1] {
        true
    } 

    else if options[input] == options[random] {
        false
    }

    else {
        false
    }

}