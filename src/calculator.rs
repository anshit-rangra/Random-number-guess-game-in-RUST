use std::io;

fn main() {

    // variable declaration
    let mut x = String::new();
    let mut y = String::new();
    let mut opr = String::new();

    // Some Statements for getting input

    println!("Welcom to basic calculator");

    println!("Enter the first value = ");
    io::stdin().read_line(&mut x).expect("Machine error");

    println!("Enter the second value = ");
    io::stdin().read_line(&mut y).expect("Machine error");

    println!("Enter Operator :-> ( + , - , * , / , % ) --> ");
    io::stdin().read_line(&mut opr).expect("Machine error");


    // Showding x and y because i want to change their type string to i32
    let opr = opr.trim();

    let x: i32 = match x.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid value of X");
            return;
        }
    };

    let y: i32 = match y.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Invalid value of X");
            return;
        }
    };

    if opr == "+" {
        let ans = add(x, y);
        println!("The sum of {x} and {y} is {ans}");
    } 
    
    else if opr == "-" {
        let ans = sub(x, y);
        println!("The difference between {x} and {y} is {ans}");
    } 
    
    else if opr == "*" {
        let ans = mul(x, y);
        println!("The product of {x} and {y} is {ans}");
    } 
    
    else if opr == "/" {
        let ans = div(x, y);
        println!("The division of {x} by {y} is {ans}");
    } 
    
    else if opr == "%" {
        let ans = md(x, y);
        println!("The remainder when {x} divide by {y} is {ans}");
    } else {
        println!("Invalid operation you want to perform");
    }

    
}

fn add(x: i32, y: i32) -> i32 {
    x+y
}

fn sub(x: i32, y: i32) -> i32 {
    x-y
}

fn mul(x: i32, y: i32) -> i32 {
    x*y
}

fn div(x:i32, y: i32) -> i32 {
    x/y
}

fn md(x: i32, y: i32) -> i32 {
    x%y
}