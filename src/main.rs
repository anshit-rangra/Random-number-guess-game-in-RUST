

fn main() {
    
    let mut str = String::from("Hello");
    let s1 = add_str(&mut str);
    
    println!("{str}");
    println!("{s1}");
    
}

fn add_str(str: &mut String) -> String {
    str.push_str(" World");
    str.to_string()
}