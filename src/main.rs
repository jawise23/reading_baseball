use rand::seq::SliceRandom;
use std::io::{self, Write};

fn main() {
    let mut score = 0;
    let mut outs = 0;
    let mut inning = 1;

    let questions = vec![
        ("What is the main character's name in the book?", "bob"),
        ("What kind of animal is the sidekick?", "dog"),
        ("What did they find in the forest?", "treasure"),
        ("Who was the villain?", "wizard"),
        ("What color was the dragon?", "red"),
    ];

    println!("Welcome to Reading Baseball!");
    println!("You’re up to bat! Answer questions to score runs.");

    let mut rng = rand::thread_rng();

    while inning <= 3 {
        println!("\n⚾ Inning {inning} — Score: {score}, Outs: {outs}");

        let (question, answer) = questions.choose(&mut rng).unwrap();
        println!("\nQuestion: {}", question);
        print!("Your answer: ");
        io::stdout().flush().unwrap();

        let mut guess = String::new();
        io::stdin().read_line(&mut guess).unwrap();
        let guess = guess.trim().to_lowercase();

        if guess == *answer {
            println!("Nice hit! You scored a run!");
            score += 1;
        } else {
            println!("Strike! The correct answer was '{}'", answer);
            outs += 1;
        }

        if outs >= 3 {
            println!("Three outs — inning over.");
            outs = 0;
            inning += 1;
        }
    }

    println!("\nGame over! Final score: {score} runs.");
}
