use std::io;

fn main() {
    loop {
        println!("Enter n:");

        // not sure about this variable name. is 'n' ok ?
        let mut user_fibonacci = String::new();

        io::stdin()
            .read_line(&mut user_fibonacci)
            .expect("Failed to read line.");

        // would like to have an explanation about what is Ok, Err, etc
        let user_fibonacci: u32 = match user_fibonacci.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number");
                continue;
            }
        };

        println!("F({user_fibonacci}) = x");
    }
}

// 0 1 1 2 3 5 8 13 21 ...
fn fibonacci(x: u32) -> u32 {
    return x;
}
