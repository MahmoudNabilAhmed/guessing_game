# Guessing Game – Rust CLI (Pro Edition)

A beautiful terminal-based number guessing game written in Rust with colors, sound effects, and best-score tracking.

### Features
- Colorful output using `owo-colors`
- Real sound effects (start, wrong guess, victory) using `rodio`
- Persistent best score in the same session
- Awesome ASCII banner on start
- Replay without restarting the program
- Single audio stream (no leaks, super clean)

### Preview
![Game in action](https://raw.githubusercontent.com/MahmoudNabilAhmed/guessing_game/main/screenshot.png)

### How to Run
```bash
git clone https://github.com/MahmoudNabilAhmed/guessing_game.git
cd guessing_game
cargo run
