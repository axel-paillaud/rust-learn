use std::io;

fn main() {
    loop {
        println!("Enter n:");

        let mut n = String::new();

        io::stdin()
            .read_line(&mut n)
            .expect("Failed to read line.");

        let n: u32 = match n.trim().parse() {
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

fn fibonacci(mut x: u32) -> u64 {
    let mut i = 0;
    let mut j = 1;

    if x == 0 {
        return 0;
    } else if x == 1 {
        return 1;
    }

    while x != 2 {
        let old_j = j;
        j += i;
        i = old_j;
        x -= 1;
    }


    i + j
}

// fn fibonacci(mut x: u32) -> u64 {
//     let mut i = 0;
//     let mut j = 1;
//
//     for element in x {
//         let old_j = j;
//         j += i;
//         i = old_j;
//     }
//
//     i
// }
