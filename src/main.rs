use rand::Rng;
use std::{cmp::Ordering, io};

fn main() {
    println!("GUESS the no. Game");

       // Generates a random no. between 0-100
        let secret_number = rand::thread_rng().gen_range(1..=100);

    loop {
 

        // Takes input from the user
        println!("Please input your guess");
        let mut guess = String::new();

        // Reads the input give by the user and if error found throws the error
        io::stdin()
            .read_line(&mut guess)
            .expect("failed to read the line");

        // Converts the string into u32 int form to compare
        let guess: u32 =  guess.trim()
                                .parse()
                                .expect("error while parsing");
                              
        //compare the both the no and give result accordingly
        match guess.cmp(&secret_number) {
            Ordering::Equal => println!("you won"),
            Ordering::Greater => println!("too big"),
            Ordering::Less => println!("too small"),
        }
    }
}
