# Rosin
Rosin is a terminal UI for exploring violin fingerboard notes, key signatures, and positions. It is built with Rust, Ratatui, and Crossterm.

<img width="1320" height="790" alt="image" src="https://github.com/user-attachments/assets/b9d7c94f-6bab-4901-bb99-646d549b96f8" />

## Run

```sh
cargo run
```

## Install on Ubuntu

Install a current stable Rust toolchain with Cargo, then run this from the project directory:

```sh
cargo install --path . --locked
```

The `.` means the current directory. From another directory, pass the project path instead:

```sh
cargo install --path /path/to/rosin --locked
```

Cargo builds and installs `rosin` in `~/.cargo/bin`. Open a new terminal, or load the Rust environment with `source "$HOME/.cargo/env"`, then run:

```sh
rosin
```

If the shell cannot find the command, make sure `~/.cargo/bin` is on your `PATH`.

## Update

After pulling changes or editing the source, reinstall from the project directory:

```sh
cargo install --path . --locked --force
```

## Uninstall

Remove the Cargo-installed executable with:

```sh
cargo uninstall rosin
```

This removes the installed command from `~/.cargo/bin`; it does not delete your project source directory.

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

## License

This project is released under the MIT License. See [LICENSE](./LICENSE) for details.

## A note from the creator

This project was written by GPT-6 Luna in one hour, at a total cost of $0.32 USD.

I recommend it to anyone as methodical as I am who needs a map for understanding where and when to use things on their journey to learn the violin. It is an incredible instrument, and I’m completely hooked on its sound and its ability to express feeling through music.

I’m also a programmer. Although I had never programmed in Rust before, it’s a language that has always caught my attention. I love TUIs, and this became a great project for learning in every direction. Now it’s time to study the code in depth and understand the inner workings of Ratatui and Rust beyond “make no mistakes.”
