use std::io;

fn main() {
    // 0 1 1 2 3 5 8 13 21 ...
    let mut user_fibonacci = String::new();

    println!("Enter n:");

    io::stdin()
        .read_line(&mut user_fibonacci)
        .expect("Failed to read line.");

    let user_fibonacci: u32 = user_fibonacci.trim().parse().expect("Please enter a valid number.");

    println!("F({user_fibonacci}) = x");
}

fn fibonacci(x: u32) -> u32 {
    return x;
}
