use std::io;

fn main() {
    loop {
        println!("Enter n:");

        let mut n = String::new();

        io::stdin()
            .read_line(&mut n)
            .expect("Failed to read line.");

        let n: u32 = match n.trim().parse() {
            Ok(93..) => {
                println!("Number out of range (max: 92)");
                continue;
            }
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number");
                continue;
            }
        };

        let fibonacci = fibonacci(n);

        println!("F({n}) = {fibonacci}");
        break;
    }
}

fn fibonacci(x: u32) -> u64 {
    let mut i = 0;
    let mut j = 1;

    for _ in 0..x {
        let old_j = j;
        j += i;
        i = old_j;
    }

    i
}
