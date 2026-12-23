use std::io;

fn main() {
    println!("Celsius / Fahreinheit Converter");
    println!("From Fahreinheit to Celsius, or Celsius to Fahreinheit ?");

    loop {
        println!("Celsius to Fahreinheit: f");
        println!("Fahreinheit to Celsius: c");

        let mut user_choice = String::new();

        io::stdin()
            .read_line(&mut user_choice)
            .expect("Failed to read line.");

        let user_choice: char = match user_choice.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Choose a letter between c and f");
                continue;
            }
        };

        match user_choice {
            'f' => {

            },
            'c' => {

            },
            _ => {

            }
        }

        if user_choice == 'f' {
            println!("Enter the temperature in Celsius:");

            let temp_in_fahreinheit = celsius_to_fahreinheit(read_temperature());

            println!("{temp_in_fahreinheit:.1}°F");
            break;
        } else if user_choice == 'c' {
            println!("Enter the temperature in Fahreinheit:");

            let temp_in_celsius = fahreinheit_to_celsius(read_temperature());

            println!("{temp_in_celsius:.1}°C");
            break;
        } else {
            println!("Choose a letter between c and f");
        }
    }
}

fn fahreinheit_to_celsius(f: f32) -> f32 {
    (f - 32.0) / 1.8
}

fn celsius_to_fahreinheit(c: f32) -> f32 {
    (c * 1.8) + 32.0
}

fn read_temperature() -> f32 {
    loop {
        let mut temperature = String::new();

        io::stdin()
            .read_line(&mut temperature)
            .expect("Failed to read line.");

        match temperature.trim().parse() {
            Ok(num) => return num,
            Err(_) => println!("Please enter a valid temperature."),
        };
    }
}
