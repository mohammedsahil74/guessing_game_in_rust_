use rand::Rng;
use std::io; //we are using a io from standard library that rust provides.
//main function.
fn main() {
    println!("Guess the number!");
    let secret_number = rand::thread_rng().gen_range(1..=100);
    println!("the secrect number is {secret_number}");
    println!("Please input your guess");

    let mut guess = String::new(); //here we are creating a empty string, where we are going to store input data of user.

    io::stdin() //using input fuction.
        .read_line(&mut guess) //taking input from user.
        .expect("failed to read line"); //error handeling i guess so.
    println!("you guessed:{guess}");
}
