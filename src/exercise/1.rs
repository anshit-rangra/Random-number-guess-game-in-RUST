use std::io;

enum Conversion {
    CtoF,
    FtoC
}

fn main () {

    let mut input = String::new();
    let mut instruction = String::new();

    println!("Enter 1 to convert Celcius to Farnehiet , enter 2 for Farnehiet to celcius");
    io::stdin().read_line(&mut instruction).expect("machine error");

    let instruction: u8 = match instruction.trim().parse() {
        Ok(data) => data,
        Err(_) => {
            println!("Invalid instruction");
            return;
        }
    };


    println!("Enter the value = ");
    io::stdin().read_line(&mut input).expect("machine error");
    
    let input : f32 = match input.trim().parse() {
        Ok(data) => data,
        Err(_) => {
            println!("Invalid input data");
            return;
        }
    };

    let conversion_type = match instruction {
        1 => Conversion::CtoF,
        2 => Conversion::FtoC,
        _ => {
            println!("Invalid instruction");
            return;
        }
    };

    let result = convert(input, conversion_type);

    println!("The answer is {result}");

}


fn convert(temp: f32, inst: Conversion) -> f32 {
    match inst {
        Conversion::CtoF => c_to_f(temp),
        Conversion::FtoC => f_to_c(temp),
    }
}

fn c_to_f(temp:f32) -> f32 {
    println!("Performing Celcius to Farnehiet operation");
    ( temp * 1.8 ) + 32_f32
}

fn f_to_c(temp: f32) -> f32 {
    println!("performing Farnehiet to Celcius operation");
    ( temp - 32_f32 ) / 1.8
}