use std::io::{self, Write};


fn main() {
    loop{
        print!("Enter a number:");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Failed to read line");

        let result = input.trim().parse::<i32>(); // convert the input to numbers to be able to carry out mathematical operations.

        if result.is_ok(){ // checks if the input is actually a number other than a text

            let b = result.unwrap(); // take the numbers inside the box to carry out calculations

            if b % 2 == 0 {
                println!("{} is an even number", b);
            }else{
                println!("{} is not even number", b);
            }
            break;
        }else {
            println!("This is not a number try again");
        }
    }
}
