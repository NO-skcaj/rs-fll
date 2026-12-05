# rs-fll
 
A match timer for FIRST LEGO League events, written in Rust with `egui`. You run matches from a setup window, and each field gets its own borderless timer window for a monitor or projector.
 
## Features
 
- 2:30 match timer with Get Ready, In Progress, 30 Seconds Left, Stopped and Game Over states
- Red and blue team panels with a progress bar
- Multiple timer screens, one per field
- Start, stop and reset controls
- Selectable sounds for match start, 30 second warning and match end
- Optional brick-style digits over a brick background
 
## Requirements
 
- A recent stable [Rust toolchain](https://rustup.rs)
- `egui` / `eframe` 0.32 or 0.33
- An audio output device
 
If you're setting up `Cargo.toml` from scratch:
 
```sh
cargo add eframe@0.33
cargo add egui_extras@0.33 --features all_loaders
cargo add image@0.25 --no-default-features --features jpeg,png
cargo add serde --features derive
cargo add confy
cargo add rodio@0.21
```
 
## Assets
 
```text
src/
├── main.rs
└── assets/
    ├── sounds/                  at least 4 .mp3 files
    └── brick_digits/
        ├── brick-background.jpg
        ├── 0-left.png  to 2-left.png
        ├── 0-mid.png   to 5-mid.png
        └── 0-right.png to 9-right.png
```
 
- The brick images are built into the program, so all of them must exist to compile, even with brick digits turned off.
- Sounds are read while the app runs. Underscores in file names show as spaces.
- The default cues are picked by alphabetical position: 1st file for match end, 2nd for start, 4th for the warning. Change them on the Sound-Effects tab.
 
## Running
 
Run from the project root, because sound paths are relative to it:
 
```sh
cargo run --release
```
 
## Running an event
 
1. **Matches:** enter each team's name and number, and use **+ Add match** for more.
2. **Sound-Effects:** choose the three cues and test them.
3. **Screens:** add one screen per field.
4. Move each timer window to its monitor and make it full screen.
5. For each match, pick it under **Next match**, click **Load next match**, then **Start match**.
6. Click **Save data** to keep your setup. Nothing is saved automatically.
 
| Button | What it does |
| --- | --- |
| Start match | Starts a loaded match and plays the start sound |
| Stop match | Freezes the clock and plays the end sound |
| Reset | Silently returns the same match to Get Ready |
| Remove screen | Removes a screen that isn't running a match |
 
A new sound cuts off the one already playing, including cues from other screens.
 
## Timer window controls
 
| Action | Result |
| --- | --- |
| Drag | Move the window |
| Double-click or F11 | Toggle full screen on the current monitor |
| Esc | Leave full screen |
 
Set your displays to **Extend** rather than Duplicate. Window positions aren't remembered between launches.
 
## Brick digits
 
Set this near the top of `src/main.rs`, then rebuild:
 
```rust
const USE_BRICK_DIGITS: bool = true;
```
 
## Saved data
 
Settings are stored with `confy` under the name `rs-fll`. On Windows this is usually `%APPDATA%\rs-fll\config\default-config.toml`.
 
The list of sound files is saved too. **After adding, removing or renaming sounds**, delete that config file so the list is rebuilt. This also erases saved matches and screens, so copy anything you need first.
 
## Troubleshooting
 
| Problem | Check |
| --- | --- |
| Crashes on first launch | `src/assets/sounds` exists and you're running from the project root |
| No sound | There are at least 4 `.mp3` files, the saved list is current and an audio device is connected |
| Build fails on `include_image!` | A brick image is missing or misnamed |
| Brick images don't appear | The `egui_extras` and `image` features above are enabled |
| Crashes on launch after an update | The saved config may be from an older version; move it aside and relaunch |
 
