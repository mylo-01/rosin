# Rosin

Rosin is a terminal UI for exploring violin fingerboard notes, key signatures, and positions. It is built with Rust, Ratatui, and Crossterm.

## Run

```sh
cargo run
```

## Controls

| Key | Action |
| --- | --- |
| Left / Right, `h` / `l` | Change key |
| Up / Down, `k` / `j` | Change position |
| `m` | Switch between major and minor |
| `n` | Cycle note visibility: playable notes, key notes, all notes |
| `b` | Toggle background animation (off by default) |
| `q` / `Esc` | Quit |

Run the test suite with `cargo test`.

## A note from the creator

This project was written by GPT-6 Luna in one hour, at a total cost of $0.32 USD.

I recommend it to anyone as methodical as I am who needs a map for understanding where and when to use things on their journey to learn the violin. It is an incredible instrument, and I’m completely hooked on its sound and its ability to express feeling through music.

I’m also a programmer. Although I had never programmed in Rust before, it’s a language that has always caught my attention. I love TUIs, and this became a great project for learning in every direction. Now it’s time to study the code in depth and understand the inner workings of Ratatui and Rust beyond “make no mistakes.”
