use rand::Rng;
// use rand::prelude::*;
use std::cmp::Ordering;
use std::io; //we are using a io from standard library that rust provides.
//main function.
fn main() {
    println!("Guess the number!");
    let secret_number = rand::rng().random_range(1..=100); //
    println!("the secrect number is {secret_number}");
    loop {
        println!("Please input your guess");

        let mut guess = String::new(); //here we are creating a empty string, where we are going to store input data of user.

        io::stdin() //using input fuction.
            .read_line(&mut guess) //taking input from user.
            .expect("failed to read line"); //error handeling i guess so.
        let guess: u32 = guess.trim().parse().expect("please type a number!");
        println!("you guessed:{guess}");
        match guess.cmp(&secret_number) {
            Ordering::Less => println!("too small"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                break;
            }
        }
    }
}
