use eframe::egui::{self, Widget, style};

use std::{
    fs::{self, File}, ops::Index, path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}}, thread::{self, JoinHandle}, time::{Duration, Instant}
};





// match left {
//     '0' => {egui::Image::new(egui::include_image!("assets/brick_digits/0-left.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '1' => {egui::Image::new(egui::include_image!("assets/brick_digits/1-left.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '2' => {egui::Image::new(egui::include_image!("assets/brick_digits/2-left.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     _   => {ui.label("left number not workin TIMER HELP!!!");},
// }
// char_img_size.x = 470.0;
// match mid {
//     '0' => {egui::Image::new(egui::include_image!("assets/brick_digits/0-mid.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '1' => {egui::Image::new(egui::include_image!("assets/brick_digits/1-mid.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '2' => {egui::Image::new(egui::include_image!("assets/brick_digits/2-mid.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '3' => {egui::Image::new(egui::include_image!("assets/brick_digits/3-mid.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '4' => {egui::Image::new(egui::include_image!("assets/brick_digits/4-mid.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '5' => {egui::Image::new(egui::include_image!("assets/brick_digits/5-mid.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     _   => {ui.label("mid number not workin TIMER HELP!!!");},
// }
// char_img_size.x = 480.0;
// match right {
//     '0' => {egui::Image::new(egui::include_image!("assets/brick_digits/0-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '1' => {egui::Image::new(egui::include_image!("assets/brick_digits/1-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '2' => {egui::Image::new(egui::include_image!("assets/brick_digits/2-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '3' => {egui::Image::new(egui::include_image!("assets/brick_digits/3-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '4' => {egui::Image::new(egui::include_image!("assets/brick_digits/4-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '5' => {egui::Image::new(egui::include_image!("assets/brick_digits/5-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '6' => {egui::Image::new(egui::include_image!("assets/brick_digits/6-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '7' => {egui::Image::new(egui::include_image!("assets/brick_digits/7-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '8' => {egui::Image::new(egui::include_image!("assets/brick_digits/8-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     '9' => {egui::Image::new(egui::include_image!("assets/brick_digits/9-right.png"))
//         .fit_to_exact_size(char_img_size).ui(ui);},
//     _   => {ui.label("right number not workin TIMER HELP!!!");},
// }






fn main() {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
                .with_always_on_top()
                .with_title("rs-fll setup"),
        ..<_>::default()
    };
    let _ = eframe::run_native(
        "RS-FLL", 
        native_options, 
        Box::new(|cc| {
                egui_extras::install_image_loaders(&cc.egui_ctx);
                Ok(Box::new(FLLRunner::new(cc)))
            }));
}

enum TimerState {
    // Get ready for next match
    PreMatch,
    // Display who is playing, time left, noises at 30 seconds left
    // Start! *play noise*
    Game,
    // GAME OVER!!! *end game noise*
    GameOver,
    // Show match scheduling, start new match, add new matches, etc
    Interrim,
}

impl Default for TimerState {
    fn default() -> Self {
        TimerState::Game // This should be "Interrim", but I'm testing
    }
}

enum RunnerState {
    MatchSetup,
    ScreenSetupRun,
    AudioSetup,
}

impl Default for RunnerState {
    fn default() -> Self {
        RunnerState::MatchSetup // This should be "Interrim", but I'm testing
    }
}

#[derive(Default, Clone, PartialEq)]
struct Team {
    name:   String,
    number: String, // This is a number, but this strings are easier
}

#[derive(Default, Clone, PartialEq)]
struct Match {
    // There are only 2 teams in FLL
    team_1:    Team,
    team_2:    Team,
}

struct FLLRunner {
    // Start of the game, or interrim timer
    timer_start:   Vec<Instant>, // vec of different screens

    screens:       usize, // How many screens you need to run
  
    timer_state:   Vec<TimerState>,  // vec of different screens
    runner_state:  RunnerState,
  
    // I could use an iterator here... I think... but I'm not a nerd
    matches:       Vec<Match>,
    match_buf:     Match,
    current_match: Vec<usize>, // vec of different screens, denotes `matches` index
    
    // This is the index for the combo box to save it
    next_game_buf: Vec<usize>, // vec of different screens, denotes `matches` index\
    
    // Sounds from .mp3
    sound_effects:    Vec<PathBuf>,
    start_sound:      usize,
    thrity_sec_sound: usize,
    end_sound:        usize,
    sound_playing:    bool,
    sound_thread_joiner: JoinHandle<()>,
}

impl Default for FLLRunner {
    // Default to one screen
    fn default() -> Self {
        Self {
            timer_start:  vec![Instant::now()],

            screens: 1, // Start off with just 1

            timer_state:  vec![TimerState::default()],
            runner_state: RunnerState::default(),

            matches:     vec![Match {
                team_1: Team { name: "Team 1 Name".to_string(), number: "Team 1 Number".to_string()},
                team_2: Team { name: "Team 2 Name".to_string(), number: "Team 2 Number".to_string()},
            }],
            match_buf: Match {
                team_1: Team { name: "Team 1 Name".to_string(), number: "Team 1 Number".to_string()},
                team_2: Team { name: "Team 2 Name".to_string(), number: "Team 2 Number".to_string()},
            },
            current_match: vec![0],

            next_game_buf: vec![0],

            sound_effects:    Self::get_files_from_dir("./src/assets/sounds"),
            start_sound:      1,
            thrity_sec_sound: 2,
            end_sound:        3,
            sound_playing:    false,
            sound_thread_joiner: thread::spawn(|| {}),
        }
    }
}

impl FLLRunner {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        catppuccin_egui::set_theme(&cc.egui_ctx, catppuccin_egui::FRAPPE);
        Self::default()
    }

    // possible exceptions: bad directory 
    fn get_files_from_dir(base_dir: &str) -> Vec<PathBuf> {
        let mut result: Vec<PathBuf> = Vec::new(); 

        // Reads a dir for files, adds their paths to a vec
        fs::read_dir(base_dir).unwrap()
            .map(|e| e.unwrap().path())
            .for_each(|e| {result.push(e);} );
        // Make sure the order is the same, I believe this is alphabetical
        result.sort();
        result
    }

    fn path_buf_sanitizer(path: &PathBuf) -> String {
        path.to_str().unwrap()
            .strip_prefix("./src/assets/sounds/").unwrap_or("str sanatize no work")
            .strip_suffix(".mp3").unwrap_or("str sanatize no work")
            .replace("_", " ")
    }

    // Usage: Self::play_sound(self.sound_effects[self.start_sound]);
    fn play_sound(&mut self, sound_path: Arc<PathBuf>) {
        if self.sound_thread_joiner.is_finished() {
            self.sound_playing = false;
        }
        
        if !self.sound_playing {
            self.sound_playing = true;
            self.sound_thread_joiner = thread::spawn(move || {
                let sound_file = File::open(sound_path.as_path()).unwrap();

                let stream_handle = rodio::OutputStreamBuilder::open_default_stream().unwrap();
                let sink = rodio::Sink::connect_new(stream_handle.mixer());

                sink.append(rodio::Decoder::try_from(sound_file).unwrap());
                
                sink.sleep_until_end();
            });
        }
    }

    fn start_timer(&mut self, screen_index: usize) {
        self.timer_start[screen_index] = Instant::now();
    }

    fn show_timer_ui(&mut self, ui: &mut egui::Ui, screen_index: usize) {
        // Check Preconditions
        if self.matches.is_empty() {
            ui.heading(egui::RichText::new("error: Add some matches to begin!"));
            // The rest of this code depends on a loaded match
            return;
        }
        if self.matches.len() < self.current_match[screen_index] {
            ui.heading(egui::RichText::new("error: please choose a valid match"));
            // The rest of this code depends on a loaded match
            return;
        }

        // Get seconds string for header
        // Matches are 2 minutes and 30 seconds
        // time_left is a whole number
        let time_left_actual = Duration::from_secs((2 * 60) + 30).as_secs() as i32 - Instant::now().duration_since(self.timer_start[screen_index]).as_secs() as i32;
        let mut time_left = time_left_actual;

        // Handle Sounds
        // Start!!!
        if time_left_actual == (2 * 60) + 30 {
            self.play_sound(Arc::<PathBuf>::new(self.sound_effects[self.start_sound].clone()));
        }

        // At 30 seconds left, we need to warn the teams
        if time_left_actual == 30 {
            self.play_sound(Arc::<PathBuf>::new(self.sound_effects[self.thrity_sec_sound].clone()));
        }

        // Matches are 2 minutes and thirty seconds long, end match after this
        if time_left_actual <= 0 {
            self.play_sound(Arc::<PathBuf>::new(self.sound_effects[self.end_sound].clone()));
            time_left = 0;
        }
        // We want time for the sound to play and for people to realize the game is over,
        // We'll use a 3 second buffer
        if time_left_actual == -3 {
            self.timer_state[screen_index] = TimerState::GameOver;
        }

        
        // Make sure its 0:03 not 0:3, add leading zero
        let mut seconds = (time_left % 60).to_string();
        if seconds.len() == 1 {
            seconds = format!("{}{}", "0", seconds);
        }
        let time = format!("{}:{}", time_left / 60, seconds); // this should be minutes:seconds

        // Print Time and teams
egui::Grid::new("timer")
    .spacing([ui.available_width() * 0.02, ui.available_height() * 0.01])
    .show(ui, |ui| {
        let available_width = ui.available_width();
        let available_height = ui.available_height();
        
        // Calculate dynamic font size based on available space
        let heading_size = (available_height * 0.08).min(available_width * 0.04).max(16.0);
        let time_size = (available_height * 0.15).min(available_width * 0.08).max(24.0);
        
        // Team 1
        egui::Grid::new(1)
            .show(ui, |ui| {
                ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_1.name)
                    .size(heading_size));
                ui.end_row();
                ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_1.number)
                    .size(heading_size * 0.9));
            });
        
        // Timer display
        if false {
            ui.horizontal(|ui| {
                let left  = time.chars().nth(0).unwrap();
                let mid   = time.chars().nth(2).unwrap();
                let right = time.chars().nth(3).unwrap();

                // Calculate image size based on available space
                let base_height = available_height * 0.6;
                let left_width = base_height * 0.54; // 650/1200 ratio
                let mid_width = base_height * 0.39;  // 470/1200 ratio
                let right_width = base_height * 0.4; // 480/1200 ratio
                
                let mut char_img_size = egui::Vec2{ x: left_width, y: base_height };
                match left {
                    '0' => {egui::Image::new(egui::include_image!("assets/brick_digits/0-left.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '1' => {egui::Image::new(egui::include_image!("assets/brick_digits/1-left.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '2' => {egui::Image::new(egui::include_image!("assets/brick_digits/2-left.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    _   => {ui.label("left number not workin TIMER HELP!!!");},
                }
                
                char_img_size.x = mid_width;
                match mid {
                    '0' => {egui::Image::new(egui::include_image!("assets/brick_digits/0-mid.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '1' => {egui::Image::new(egui::include_image!("assets/brick_digits/1-mid.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '2' => {egui::Image::new(egui::include_image!("assets/brick_digits/2-mid.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '3' => {egui::Image::new(egui::include_image!("assets/brick_digits/3-mid.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '4' => {egui::Image::new(egui::include_image!("assets/brick_digits/4-mid.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '5' => {egui::Image::new(egui::include_image!("assets/brick_digits/5-mid.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    _   => {ui.label("mid number not workin TIMER HELP!!!");},
                }
                
                char_img_size.x = right_width;
                match right {
                    '0' => {egui::Image::new(egui::include_image!("assets/brick_digits/0-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '1' => {egui::Image::new(egui::include_image!("assets/brick_digits/1-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '2' => {egui::Image::new(egui::include_image!("assets/brick_digits/2-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '3' => {egui::Image::new(egui::include_image!("assets/brick_digits/3-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '4' => {egui::Image::new(egui::include_image!("assets/brick_digits/4-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '5' => {egui::Image::new(egui::include_image!("assets/brick_digits/5-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '6' => {egui::Image::new(egui::include_image!("assets/brick_digits/6-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '7' => {egui::Image::new(egui::include_image!("assets/brick_digits/7-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '8' => {egui::Image::new(egui::include_image!("assets/brick_digits/8-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    '9' => {egui::Image::new(egui::include_image!("assets/brick_digits/9-right.png"))
                        .fit_to_exact_size(char_img_size).ui(ui);},
                    _   => {ui.label("right number not workin TIMER HELP!!!");},
                }
            });
        } else {
            ui.heading(egui::RichText::new(time).size(time_size));
        }
        
        // Team 2
        egui::Grid::new(2)
            .show(ui, |ui| {
                ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_2.name)
                    .size(heading_size));
                ui.end_row();
                ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_2.number)
                    .size(heading_size * 0.9));
            });
    });
    }

    fn show_match_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Match Setup Menu");
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.separator();

            // Enumeration is for IDs. Grids don't have unique IDs so we have to implement it ourselves.
            for (i, m) in (&mut self.matches).iter_mut().enumerate() {
                egui::Grid::new(i)
                    .min_col_width(300.0)
                    .show(ui, |ui| {
                    ui.add( egui::TextEdit::singleline(&mut m.team_1.name));
                    ui.add( egui::TextEdit::singleline(&mut m.team_1.number));
                    if ui.button("Reset").clicked() {
                        m.team_1 = Team::default();
                    }
                    ui.end_row();

                    ui.add( egui::TextEdit::singleline(&mut m.team_2.name));
                    ui.add( egui::TextEdit::singleline(&mut m.team_2.number));
                    if ui.button("Reset").clicked() {
                        m.team_2 = Team::default();
                    }
                    ui.end_row();
                });
                ui.separator();
            }
            ui.label("Create new Match!");
            egui::Grid::new(-1)
                .min_col_width(300.0)
                .show(ui, |ui| {
                    ui.add( egui::TextEdit::singleline(&mut self.match_buf.team_1.name));
                    ui.add( egui::TextEdit::singleline(&mut self.match_buf.team_1.number));
                    ui.end_row();

                    ui.add( egui::TextEdit::singleline(&mut self.match_buf.team_2.name));
                    ui.add( egui::TextEdit::singleline(&mut self.match_buf.team_2.number));
                    ui.end_row();
                    if ui.button("Submit").clicked() {
                        // Cloning is fine here because it should only be run once when clicked, not every repaint
                        self.matches.push(self.match_buf.clone());
                    }
                });
        });
    }

    fn show_screen_setup_ui(&mut self, ui: &mut egui::Ui) {
        let width: f32 = ui.available_width() / (self.screens + 1) as f32;
        egui::Grid::new("screen_setup")
            .show(ui, |ui| {
                for i in 0..self.screens {
                    ui.set_min_width(width);
                    egui::Frame::new()
                        .show(ui, |ui| {
                            ui.label(egui::RichText::new(format!("Screen {}", i)));
                        });
                    
                    egui::Grid::new(i)
                        .show(ui, |ui| {
                            if ui.button("Start").clicked() {
                                self.start_timer(i);
                                self.timer_state[i] = TimerState::Game;
                            }

                            // Next game stuff, check if combo box buf exists
                            if self.next_game_buf.get(i).is_none() {
                                self.next_game_buf[i] = 0;
                            }
                            if ui.button("PreMatch").clicked() {
                                self.current_match[i] = self.next_game_buf[i];
                                self.timer_state[i] = TimerState::PreMatch;
                            }
                            egui::ComboBox::from_id_salt(i)
                                .selected_text(format!("Next match is {}", self.next_game_buf[i]))
                                .show_ui(ui, |ui| {
                                    for (m_index, _m) in self.matches.iter().enumerate() {
                                        ui.selectable_value(&mut self.next_game_buf[i], m_index, format!("Match {}",m_index.to_string()));
                                    }
                                });

                            if ui.button("Delete").clicked() {
                                self.screens = self.screens - 1;
                                self.timer_state.remove(i);
                                self.timer_start.remove(i);
                                self.current_match.remove(i);
                                self.next_game_buf.remove(i);
                            }
                        });
                        if i % 2 == 0 {
                            ui.end_row();
                        }
                }
        });
        ui.separator();

        // Add new screen button
        ui.set_max_width(width);
        if ui.button(egui::RichText::new("Add New Button")).clicked() {
                // This initializes everything and increments the number of screens
                // Shows how not-architected this was lol
                self.screens = self.screens + 1;
                self.timer_state.push(TimerState::default());
                self.timer_start.push(Instant::now());
                self.current_match.push(0);
                self.next_game_buf.push(0);
        }
    }

    fn show_audio_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Audio Settings");

        egui::Grid::new("Sound Changers")
            .show(ui, |ui| {
                egui::ComboBox::from_id_salt(1)
                    .selected_text(format!("The start sound is {}", Self::path_buf_sanitizer(&self.sound_effects[self.start_sound])))
                    .show_ui(ui, |ui| {
                        for (audio_index, audio_path) in self.sound_effects.iter().enumerate() {
                            ui.selectable_value(&mut self.start_sound, audio_index, Self::path_buf_sanitizer(audio_path));
                        }
                    });

                egui::ComboBox::from_id_salt(2)
                    .selected_text(format!("The thirty second warning sound is {}", Self::path_buf_sanitizer(&self.sound_effects[self.thrity_sec_sound])))
                    .show_ui(ui, |ui| {
                        for (audio_index, audio_path) in self.sound_effects.iter().enumerate() {
                            ui.selectable_value(&mut self.thrity_sec_sound, audio_index, Self::path_buf_sanitizer(audio_path));
                        }
                    });

                egui::ComboBox::from_id_salt(3)
                    .selected_text(format!("The ending sound is {}", Self::path_buf_sanitizer(&self.sound_effects[self.end_sound])))
                    .show_ui(ui, |ui| {
                        for (audio_index, audio_path) in self.sound_effects.iter().enumerate() {
                            ui.selectable_value(&mut self.end_sound, audio_index, Self::path_buf_sanitizer(audio_path));
                        }
                    });
            });

        for effect in self.sound_effects.clone().iter() {
            egui::Grid::new(effect)
                .show(ui, |ui| {
                    ui.label(Self::path_buf_sanitizer(&effect));
                    if ui.button("Play Sound").clicked() {
                        self.play_sound(Arc::<PathBuf>::new(effect.clone()));
                    }
                });
        }
    }
}

impl eframe::App for FLLRunner {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        
        // For extra timer screens
        for i in 0..(self.screens) {
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of(i), 
                egui::ViewportBuilder::default()
                        .with_title("rs-fll timer")
                        .with_inner_size([1920.0, 1080.0]),
                |_ui, _class| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        match self.timer_state[i] {
                            TimerState::PreMatch   => todo!(),
                            TimerState::Game       => {self.show_timer_ui(ui, i); ctx.request_repaint_after_secs(1.0);},
                            TimerState::GameOver   => todo!(),
                            TimerState::Interrim   => todo!(),
                        }
                    });
                });
            });
        }
        
        egui::CentralPanel::default().show(ctx, |ui| {

            // Handle the topbar
            egui::MenuBar::new().ui(ui, |ui| {
                if ui.button("Matches").clicked() {
                    self.runner_state = RunnerState::MatchSetup;
                }
                if ui.button("Screen").clicked() {
                    self.runner_state = RunnerState::ScreenSetupRun;
                }
                if ui.button("Audio").clicked() {
                    self.runner_state = RunnerState::AudioSetup;
                }
            });

            
            match self.runner_state {
                RunnerState::MatchSetup     => self.show_match_setup_ui(ui),
                RunnerState::ScreenSetupRun => self.show_screen_setup_ui(ui),
                RunnerState::AudioSetup     => self.show_audio_setup_ui(ui),
            }

        });
    }
}