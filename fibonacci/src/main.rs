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

        let fibonacci = fibonacci(user_fibonacci);

        println!("F({user_fibonacci}) = {fibonacci}");
        break;
    }
}

fn fibonacci(mut x: u32) -> u32 {
    let mut i = 0;
    let mut j = 1;
    let mut old_j;

    if x == 0 {
        return 0;
    } else if x == 1 {
        return 1;
    }

    while x != 2 {
        old_j = j;
        j += i;
        i = old_j;
        x -= 1;
    }


    return i + j;
}
