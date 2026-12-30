use std::io;

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn sub(a: i32, b: i32) -> i32 {
    a - b
}

fn mul(a: i32, b: i32) -> i32 {
    a * b
}

fn div(a: i32, b: i32) -> i32 {
    a / b
}

pub fn calculate() {
    let first_number = loop {
        println!("First Number: ");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        match input.trim().parse::<i32>() {
            Ok(num) => break num,
            Err(_) => println!("Please provide a valid number!"),
        }
    };

    let second_number = loop {
        println!("Second Number: ");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        match input.trim().parse::<i32>() {
            Ok(num) => break num,
            Err(_) => println!("Please provide a valid number!"),
        }
    };

    let result = loop {
        println!("What operation do you want to perform? (+, -, *, /)");

        let mut input = String::new();

        io::stdin()
            .read_line(&mut input)
            .expect("Failed to read input");

        match input.trim() {
            "+" => break add(first_number, second_number),
            "-" => break sub(first_number, second_number),
            "*" => break mul(first_number, second_number),
            "/" => {
                if second_number == 0 {
                    println!("Cannot divide by zero!");
                } else {
                    break div(first_number, second_number);
                }
            }
            _ => println!("Invalid operation! Try again."),
        }
    };

    println!("Result: {}", result);
}
