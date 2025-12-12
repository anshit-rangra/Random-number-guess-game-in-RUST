use std::io;

fn main() {
    let mut input = String::new();
    println!("Enter number for printing table = ");
    io::stdin().read_line(&mut input).expect("machine error");

    let input: i32 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid input");
            return;
        }
    };

    for i in 1..=10 {
        println!("{input} X {i} = {}", input*i);
    }

}