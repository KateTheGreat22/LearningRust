use std::io::{self, Write};
use rand::Rng; // This allows us to use random number generators

struct Hangman {
    secret_word: String,
    guessed_letters: Vec<char>,
    lives: u32,
}

impl Hangman {
    fn new(word: &str, lives: u32) -> Hangman {
        Hangman {
            secret_word: word.to_lowercase(),
            guessed_letters: Vec::new(),
            lives,
        }
    }

    fn draw_hangman(&self) { //This is the art for the game
        let art = match self.lives {
            6 => "\n  +---+\n  |   |\n      |\n      |\n      |\n      |\n=========",
            5 => "\n  +---+\n  |   |\n  O   |\n      |\n      |\n      |\n=========",
            4 => "\n  +---+\n  |   |\n  O   |\n  |   |\n      |\n      |\n=========",
            3 => "\n  +---+\n  |   |\n  O   |\n /|   |\n      |\n      |\n=========",
            2 => "\n  +---+\n  |   |\n  O   |\n /|\\  |\n      |\n      |\n=========",
            1 => "\n  +---+\n  |   |\n  O   |\n /|\\  |\n /    |\n      |\n=========",
            0 => "\n  +---+\n  |   |\n  O   |\n /|\\  |\n / \\  |\n      |\n=========",
            _ => "",
        };
        println!("{}", art);
    }

    fn display_progress(&self) {
        print!("Word: ");
        for c in self.secret_word.chars() {
            if self.guessed_letters.contains(&c) {
                print!("{} ", c);
            } else {
                print!("_ ");
            }
        }
        io::stdout().flush().unwrap();
        println!("\nLives left: {}", self.lives);
    }

    fn get_user_input(&self) -> char {
        loop {
            print!("Guess a letter: ");
            io::stdout().flush().unwrap();

            let mut input = String::new();
            io::stdin()
                .read_line(&mut input)
                .expect("Failed to read line");

            match input.trim().to_lowercase().chars().next() {
                Some(c) if c.is_alphabetic() => return c,
                _ => println!("Please enter a valid single letter."),
            }
        }
    }

    fn process_guess(&mut self, c: char) {
        if self.guessed_letters.contains(&c) {
            println!("\nYou already guessed '{}'!", c);
        } else {
            self.guessed_letters.push(c);
            if self.secret_word.contains(c) {
                println!("\nNice! '{}' is in the word.", c);
            } else {
                println!("\nSorry, '{}' is not there.", c);
                self.lives -= 1;
            }
        }
    }
}

fn main() {
    println!("--- Welcome to Rust Hangman ---");

    // 1. Create a list (Vector) of possible words
    let word_list = vec![
        "rustacean", "programming", "compiler", "variable", 
        "ownership", "structure", "function", "library"
    ];

    // 2. Pick a random index from the list
    let mut rng = rand::thread_rng();
    let random_index = rng.gen_range(0..word_list.len());
    let selected_word = word_list[random_index];

    // 3. Start the game with the random word
    let mut game = Hangman::new(selected_word, 6);

    while game.lives > 0 {
        game.draw_hangman();
        game.display_progress();
        
        let guess = game.get_user_input();
        game.process_guess(guess);

        let is_won = game.secret_word.chars().all(|c| game.guessed_letters.contains(&c));
        
        if is_won {
            game.draw_hangman();
            println!("\nCongratulations! You guessed the word: {}", game.secret_word);
            return; 
        }
    }

    game.draw_hangman();
    println!("\nGame Over! The word was: '{}'.", game.secret_word);
}
