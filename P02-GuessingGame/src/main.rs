use std::io;
use rand::prelude::*;
fn main() {
    println!("************************************");
    println!("***      02 - Guessing Game      ***");
    println!("************************************");
    println!("");
    println!("");
    println!("");

    let mut lives: u32 = 4;
    let rand_num: u32 = rand::rng().random_range(1..=100);
    
    loop 
    {
        let mut guess: String = String::new();

        // Loosing case
        if lives == 0
        {
            println!("You have ran out of lives the number was: {rand_num}");
            break;
        }

        println!("Guess a secret number from 1 to 100, Lives: {lives}");

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        // Guess Parsing
        let guess: u32 = guess.trim()
            .parse()
            .expect("Insert a number please");

        if guess == rand_num
        {
            println!("You guessed Correctly!!!");
            break;   
        }
        else if guess >= rand_num
        {
            println!("The guess was too big");
        } 
        else 
        {
            println!("The guess was too small")
        }

        lives -= 1;
    }
}
