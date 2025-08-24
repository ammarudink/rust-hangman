# Rust Hangman 🎮

A simple command-line Hangman game written in **Rust**.  
Supports **Single Player** (random word) and **Multiplayer** (set a word for another player).  
Game progress and scoreboard are saved in JSON files.

## How to Run
```bash
git clone https://github.com/<your-username>/rust-hangman.git
cd rust-hangman
cargo run
```

## Features
- Single & Multiplayer modes  
- Save & load game  
- Persistent scoreboard  
- ASCII hangman graphics  

## Example Gameplay
```
Word: _ _ m p u t e r
Guessed letters: {'a', 'd', 'm', 'p', 'u', 't', 'e', 'f', 'r'}
Attempts left: 3

  +---+
  O   |
 /|\  |
 /    |
     ===
```