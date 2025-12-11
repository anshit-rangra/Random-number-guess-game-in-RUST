use std::io;

fn main() {
    // Declaring variables
    let mut weight = String::new();
    let mut height = String::new();

    // Taking input from user - Height and Weight

    println!("Enter you weight in KG's = ");

    io::stdin().read_line(&mut weight).expect("Machine Error");

    println!("Enter you height in term of meters = ");
    io::stdin().read_line(&mut height).expect("Machine Error");

    // showding --- change the type of input | handling exception also

    let height: f32 = match height.trim().parse() {
        Ok(height) => height,
        Err(_) => {
            println!("Invalid height");
            return;
        }
    };

    let weight: f32 = match weight.trim().parse() {
        Ok(weight) => weight,
        Err(_) => {
            println!("Invalid weight");
            return;
        }
    };

    let bmi: f32 = weight / height.powf(2_f32);

    println!("The BMI I calculated using weight {weight} and height {height} is {bmi}");

}