use std::{cmp::Ordering, io};


#[derive(Debug)]

enum NumberKind {
    NegativeEven,
    NegativeOdd,
    Zero,
    PositiveEven,
    PositiveOdd,
}

fn main() {

    loop {
    
    let mut num = String::new();
    println!("Enter any number or q to exit = ");
    io::stdin().read_line(&mut num).expect("Machine error");

    if num.trim() == "q" {
        println!("Program end !!");
        break;
    }

    let num = match num.trim().parse::<i64>() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid Input");
            continue;
        }
    };

    let result = classify(num);

    println!("Your given number is {:?}", result);

    }


}



fn classify(n: i64) -> NumberKind {

    match n.cmp(&0) {
        Ordering::Less if n % 2 == 0 => NumberKind::NegativeEven,
        Ordering::Less => NumberKind::NegativeOdd,
        Ordering::Equal => NumberKind::Zero,
        Ordering::Greater if n % 2 == 0 => NumberKind::PositiveEven,
        Ordering::Greater => NumberKind::PositiveOdd,
    }

}