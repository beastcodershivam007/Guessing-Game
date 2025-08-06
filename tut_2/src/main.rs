extern crate rand;

use std::io;
use rand::Rng;
use std::cmp::Ordering;


fn main() {
    println!("Guessing Game");

    let secret_number = rand::thread_rng().gen_range(1..100);
    println!("{}",secret_number);

    loop {

    println!("Please input your number");
    let mut guess = String::new();

    io::stdin()

         .read_line(&mut guess)
         .expect("failed to read user input");
    let guess: u32 = match guess.trim().parse() {
        Ok(num) => num,
        Err(_) => continue,
      };

      println!("Your guessed number is: - {}", guess);
      match guess.cmp(&secret_number) {
            Ordering::Greater => println!("Number is too big"),
            Ordering::Less => println!("Number is too small"),
            Ordering::Equal => { println!("Great, You Won");  break;}
      }

    }
    
}