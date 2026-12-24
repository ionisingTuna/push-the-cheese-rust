# Push The Cheese 2 · Rust

https://github.com/user-attachments/assets/822ba8a6-c9fe-4bae-a513-5f4758a8084b

**[Watch the 8 second promo](./promo/promo.mp4)**

Two players. One screen. One cheese. A local two-player Rust remake of [Push The Cheese 2](https://github.com/ionisingTuna/push-the-cheese-2).

Red taps the left half to push right. Blue taps the right half to push left. Drive the cheese through the far edge to score. The cheese returns to the centre after each goal. First to three wins.

| Action | Touch / mouse | Keyboard |
| --- | --- | --- |
| Start or play again | Start Match / Play Again | Enter |
| Push for red | Tap the left half | A |
| Push for blue | Tap the right half | L |
| Toggle score calls | Sound button | M |

Use landscape on a phone for the largest rink. Each new touch counts once, and two players can tap at the same time. The game calls the score aloud, red first, and has separate calls for ties and wins. A new goal replaces any still-playing score call.

## Screenshots

![The Rust remake mid-match. Red leads blue 2 to 1, and the cheese is on the blue side of the rink](./mid-match.png)

A local two-player match in the desktop build.

## Run on desktop

Install Rust with [rustup](https://rustup.rs/). On Debian/Ubuntu, install `libasound2-dev` and have a working OpenGL window session. Then run:

```sh
cargo run --locked --release
```

## Run in a browser

The game is compiled to WebAssembly. The page loads the bundled Macroquad runtime locally, without a CDN. No server-side game logic or user accounts are needed.

```sh
rustup target add wasm32-unknown-unknown
python3 build-web.py
python3 -m http.server --bind 127.0.0.1 --directory dist 8000
```

Open `http://127.0.0.1:8000` in a browser with WebGL. The browser build is suitable for touch screens; no native Android or iOS package is included.

## Verify

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

`game.rs` owns the rules and tests. `main.rs` handles the window, input, drawing and audio. `score-audio.pack` holds seven mono Ogg Vorbis clips synthesized with eSpeak NG (English GB, 155 words per minute), in the order of the `Voice` enum. Each clip is stored as a 4-byte little-endian length followed by its Ogg bytes. The remake uses newly drawn vector art and new score recordings, not the original game's assets.
