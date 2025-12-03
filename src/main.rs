use owo_colors::OwoColorize;
use rand::Rng;
use rodio::{Decoder, OutputStreamBuilder, Sink};
use std::{cmp::Ordering, fs::File, io, io::BufReader};

// ===============================================================
// Play sound functions
// ===============================================================
// Play sound using SAME mixer for entire game
fn play_sound(mixer: &rodio::mixer::Mixer, path: &str) {
    if let Ok(file) = File::open(path) {
        if let Ok(source) = Decoder::try_from(BufReader::new(file)) {
            let sink = Sink::connect_new(mixer);
            sink.append(source);
            sink.detach();
        }
    }
}
// ===============================================================

fn main() {
    // Create ONE audio stream for the entire program
    let stream_handle =
        OutputStreamBuilder::open_default_stream().expect("Failed to open audio stream");
    let mixer = stream_handle.mixer();
    let mut best_score: Option<u32> = None;

    clear_screen();
    banner();
    play_sound(&mixer, "sounds/start.mp3");

    loop {
        let secret = rand::rng().random_range(1..=100);
        let mut attempts = 0;

        println!(
            "{}",
            "I’m thinking of a number between 1 and 100..."
                .bright_blue()
                .bold()
        );

        loop {
            print!("{}", "\nEnter your guess: ".bright_yellow().bold());
            flush();

            let mut input = String::new();
            io::stdin().read_line(&mut input).expect("Input error");

            let guess: u32 = match input.trim().parse() {
                Ok(n) => n,
                Err(_) => {
                    println!("{}", "⚠ Please enter a valid number!".red().bold());
                    continue;
                }
            };

            attempts += 1;

            println!(
                "{} {}  {} {}",
                "→ You guessed:".cyan(),
                guess.to_string().cyan().bold(),
                "| Attempts:".purple(),
                attempts.to_string().purple().bold()
            );

            match guess.cmp(&secret) {
                Ordering::Less => {
                    println!("{}", "Too small!".red().bold());
                    play_sound(&mixer, "sounds/game over.mp3");
                }
                Ordering::Greater => {
                    println!("{}", "Too big!".red().bold());
                    play_sound(&mixer, "sounds/game over.mp3");
                }
                Ordering::Equal => {
                    // Update best score
                    match best_score {
                        Some(best) => {
                            if attempts < best {
                                best_score = Some(attempts);
                                println!("{}", "🏆 New Best Score!".bright_green().bold());
                            }
                        }
                        None => {
                            best_score = Some(attempts);
                            println!("{}", "🏆 First score saved!".bright_green().bold());
                        }
                    }

                    // Show best score
                    if let Some(best) = best_score {
                        println!(
                            "{} {} {}",
                            "Your Best Score:".cyan(),
                            best.to_string().cyan().bold(),
                            "attempt(s)".cyan()
                        );
                    }

                    println!("\n{}", "✔ YOU WIN!".green().bold());
                    println!(
                        "{} {}",
                        "The number was:".green(),
                        secret.to_string().green().bold()
                    );
                    println!(
                        "{} {} {}",
                        "You got it in".green(),
                        attempts.to_string().green().bold(),
                        "attempt(s)!".green()
                    );

                    play_sound(&mixer, "sounds/win.mp3");

                    // Ask replay
                    print!("\n{} ", "Play again? (y/n):".bright_yellow().bold());
                    flush();

                    let mut answer = String::new();
                    io::stdin().read_line(&mut answer).unwrap();
                    if !answer.trim().to_lowercase().starts_with('y') {
                        println!("{}", "\nThanks for playing! Goodbye!".bright_blue());
                        return;
                    }

                    clear_screen();
                    banner();
                    break;
                }
            }
        }
    }
}

// ===============================================================
// Utility functions
// ===============================================================
fn clear_screen() {
    print!("\x1B[2J\x1B[1;1H");
}

fn flush() {
    use std::io::Write;
    std::io::stdout().flush().unwrap();
}

fn banner() {
    println!(
        "{}",
        r#"
  ██████  ███████  ███████ ███████ ████████ 
 ██       ██   ██ ██      ██         ██    
 ██   ███ ██████  █████   ███████    ██    
 ██    ██ ██   ██ ██           ██    ██    
  ██████  ██   ██ ███████ ███████    ██    

        GUESS  THE  NUMBER — CLI PRO EDITION
"#
        .bright_green()
        .bold()
    );
}
