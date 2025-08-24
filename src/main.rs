use std::collections::HashSet;
use std::fs::File;
use std::io::{self, BufReader, BufWriter, Write};
use rand::seq::SliceRandom;
use serde::{Serialize, Deserialize};

const WORDS: &[&str] = &["rustacean", "programming", "computer", "university", "hangman", "terminal"];
const MAX_ATTEMPTS: u8 = 6;

#[derive(Serialize, Deserialize)]
struct GameState {
    word: String,  
    guessed_letters: HashSet<char>,   
    attempts_left: u8,  
    player_name: String, 
    multiplayer: bool, 
}

#[derive(Serialize, Deserialize, Default)]
struct Scoreboard {
    games_played: u32, 
    wins: u32, 
    results: Vec<(String, String)>, 
}

fn main() {
    println!("Welcome to Hangman!");  
    loop {
        println!("\n1. Start a new game\n2. Continue saved game\n3. View scoreboard\n4. Exit"); 
        print!("Enter your choice: ");
        io::stdout().flush().unwrap(); 

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();  

        match choice.trim() {
            "1" => start_new_game(),
            "2" => load_game(),
            "3" => view_scoreboard(),
            "4" => break,
            _ => println!("Invalid choice, please try again."),   
        }
    }
}

fn start_new_game() {
    print!("Enter your name: ");
    io::stdout().flush().unwrap(); 
    let mut player_name = String::new();
    io::stdin().read_line(&mut player_name).unwrap(); 
    let player_name = player_name.trim().to_string();

    println!("\n1. Single Player\n2. Multiplayer");
    print!("Select game mode: ");
    io::stdout().flush().unwrap();
    let mut mode_choice = String::new();
    io::stdin().read_line(&mut mode_choice).unwrap();

    let (word, multiplayer) = match mode_choice.trim() {
        "1" => (
            WORDS.choose(&mut rand::thread_rng()).unwrap().to_string(),
            false,
        ),
        "2" => {
            print!("Player 1, enter the word for Player 2 to guess: ");
            io::stdout().flush().unwrap();
            let mut input_word = String::new();
            io::stdin().read_line(&mut input_word).unwrap();
            let input_word = input_word.trim().to_string();
            clear_screen();
            (input_word, true)
        }
        _ => {
            println!("Invalid choice. Defaulting to single player.");
            (
                WORDS.choose(&mut rand::thread_rng()).unwrap().to_string(),
                false,
            )
        }
    };

    let game_state = GameState {
        word,
        guessed_letters: HashSet::new(),
        attempts_left: MAX_ATTEMPTS,
        player_name,
        multiplayer,
    };

    play_game(game_state);
}

fn load_game() {
    if let Ok(file) = File::open("saved_game.json") {
        let reader = BufReader::new(file);
        if let Ok(game_state) = serde_json::from_reader(reader) {
            play_game(game_state);
        } else {
            println!("Failed to load the saved game.");
        }
    } else {
        println!("No saved game found.");
    }
}

fn play_game(mut state: GameState) {
    while state.attempts_left > 0 {
        display_game_state(&state);

        if state.word.chars().all(|c| state.guessed_letters.contains(&c)) {
            println!(
                "Congratulations, {}! You've guessed the word: {}",
                state.player_name, state.word
            );
            update_scoreboard(&state.player_name, true);
            return;
        }

        print!("Enter your guess (single letter or the whole word): ");
        io::stdout().flush().unwrap();
        let mut guess = String::new();
        io::stdin().read_line(&mut guess).unwrap();
        let guess = guess.trim();

        if guess.len() == 1 {
            let letter = guess.chars().next().unwrap();
            if state.guessed_letters.contains(&letter) {
                println!("You've already guessed that letter.");
            } else if state.word.contains(letter) {
                println!("Good guess!");
                state.guessed_letters.insert(letter);
            } else {
                println!("Wrong guess!");
                state.attempts_left -= 1;
                state.guessed_letters.insert(letter);
            }
        } else {
            if guess.eq_ignore_ascii_case(&state.word) {
                println!(
                    "Congratulations, {}! You've guessed the word: {}",
                    state.player_name, state.word
                );
                update_scoreboard(&state.player_name, true);
                return;
            } else {
                println!("Incorrect guess!");
                state.attempts_left -= 1;
            }
        }

        save_game(&state);
    }

    println!("Game over! The word was: {}", state.word);
    update_scoreboard(&state.player_name, false);
}

fn display_game_state(state: &GameState) {
    let word_display: String = state
        .word
        .chars()
        .map(|c| if state.guessed_letters.contains(&c) { c } else { '_' })
        .collect();
    println!("\nWord: {}", word_display);
    println!("Guessed letters: {:?}", state.guessed_letters);
    println!("Attempts left: {}", state.attempts_left);
    display_hangman(state.attempts_left);
}

fn display_hangman(attempts_left: u8) {
    let hangman_stages = [
        "  +---+\n      |\n      |\n      |\n     ===",
        "  +---+\n  O   |\n      |\n      |\n     ===",
        "  +---+\n  O   |\n  |   |\n      |\n     ===",
        "  +---+\n  O   |\n /|   |\n      |\n     ===",
        "  +---+\n  O   |\n /|\\  |\n      |\n     ===",
        "  +---+\n  O   |\n /|\\  |\n /    |\n     ===",
        "  +---+\n  O   |\n /|\\  |\n / \\  |\n     ===",
    ];
    println!("{}", hangman_stages[(MAX_ATTEMPTS - attempts_left) as usize]);
}

fn save_game(state: &GameState) {
    if let Ok(file) = File::create("saved_game.json") {
        let writer = BufWriter::new(file);
        if serde_json::to_writer(writer, &state).is_err() {
            println!("Failed to save the game.");
        }
    }
}

fn view_scoreboard() {
    if let Ok(file) = File::open("scoreboard.json") {
        let reader = BufReader::new(file);
        if let Ok(scoreboard) = serde_json::from_reader::<_, Scoreboard>(reader) {
            println!("\nGames played: {}", scoreboard.games_played);
            println!("Wins: {}", scoreboard.wins);
            println!("\nGame Results:");
            for (player, result) in &scoreboard.results {
                println!("{}: {}", player, result);
            }
        } else {
            println!("No scoreboard data found.");
        }
    } else {
        println!("No scoreboard data found.");
    }
}

fn update_scoreboard(player_name: &str, won: bool) {
    let mut scoreboard = if let Ok(file) = File::open("scoreboard.json") {
        let reader = BufReader::new(file);
        serde_json::from_reader(reader).unwrap_or_default()
    } else {
        Scoreboard::default()
    };

    scoreboard.games_played += 1;
    if won {
        scoreboard.wins += 1;
        scoreboard.results.push((player_name.to_string(), "Won".to_string()));
    } else {
        scoreboard.results.push((player_name.to_string(), "Lost".to_string()));
    }

    if let Ok(file) = File::create("scoreboard.json") {
        let writer = BufWriter::new(file);
        serde_json::to_writer(writer, &scoreboard).unwrap();
    }
}

fn clear_screen() {
    print!("{esc}c", esc = 27 as char);
}