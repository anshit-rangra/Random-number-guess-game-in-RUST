

fn main() {
    
    for i in 1..=5 {
        let mut str = String::new();

        for _ in 1..=5-i {
            str.push_str(" ");
        }

        for _ in 1..=2*i-1 {
            str.push_str("*");
        }

        println!("{str}");
    }
    
}