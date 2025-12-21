use eframe::{egui::{self, Widget, style, vec2}, emath::Numeric};
use serde::{Serialize, Deserialize};

use std::{
    fs::{self, File}, path::PathBuf, sync::Arc, thread::{self, JoinHandle}, time::{Duration, Instant, SystemTime}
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

#[derive(Serialize, Deserialize, Clone, Copy)]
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

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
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

#[derive(Serialize, Deserialize, Clone, Copy)]
struct TimerScreenData {
    timer_state:   TimerState,
    current_match: usize,
    next_game_buf: usize,
}

impl Default for TimerScreenData {
    fn default() -> Self {
        Self { 
            timer_state: TimerState::default(), 
            current_match: 0,
            next_game_buf: 0, 
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq)]
struct Team {
    name:   String,
    number: String, // This is a number, but this strings are easier
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, PartialEq)]
struct Match {
    // There are only 2 teams in FLL
    team_1:    Team,
    team_2:    Team,
}

#[derive(Serialize, Deserialize, Clone)]
struct AppConfig {
    // Start of the game, or interrim timer
    timer_screens: Vec<TimerScreenData>,
  
    // Matches defined in runner
    matches:       Vec<Match>,
    
    // Runner Data
    match_buf:     Match,
    runner_state:  RunnerState,
    
    // Sounds Data
    sound_effects:    Vec<PathBuf>,
    start_sound:      usize,
    thrity_sec_sound: usize,
    end_sound:        usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            timer_screens: vec![TimerScreenData::default()],
        
            matches: vec![Match {
                team_1: Team { name: "Team 1 Name".to_string(), number: "Team 1 Number".to_string()},
                team_2: Team { name: "Team 2 Name".to_string(), number: "Team 2 Number".to_string()},
            }],
            match_buf: Match {
                team_1: Team { name: "Team 1 Name".to_string(), number: "Team 1 Number".to_string()},
                team_2: Team { name: "Team 2 Name".to_string(), number: "Team 2 Number".to_string()},
            },

            runner_state:     RunnerState::ScreenSetupRun,

            sound_effects:    FLLRunner::get_files_from_dir("./src/assets/sounds"),
            start_sound:      1,
            thrity_sec_sound: 3,
            end_sound:        0,
        }
    }
}

struct FLLRunner {
    config:           AppConfig,
    sound_playing:    bool,
    sound_thread_joiner: JoinHandle<()>,
    start_times:   Vec<Instant>,
}

impl Default for FLLRunner {
    // Default to one screen
    fn default() -> Self {
        Self {
            config: confy::load("rs-fll", None).unwrap(), // There shouldn't be a possible error route
            start_times: vec![Instant::now()],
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
        // We want to error out here
        fs::read_dir(base_dir).unwrap()
            .map(|e| e.unwrap().path())
            .for_each(|e| {result.push(e);} );
        // Make sure the order is the same, I believe this is alphabetical
        result.sort();
        result
    }

    fn path_buf_sanitizer(path: &PathBuf) -> String {
        path.to_str().unwrap_or("str sanatize no work")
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
        self.start_times[screen_index] = Instant::now();
    }

    fn show_timer_ui(&mut self, ui: &mut egui::Ui, screen_index: usize) {
        // Check Preconditions
        if self.config.matches.is_empty() {
            ui.heading(egui::RichText::new("error: Add some matches to begin!"));
            // The rest of this code depends on a loaded match
            return;
        }
        if self.config.matches.len() < self.config.timer_screens[screen_index].current_match {
            ui.heading(egui::RichText::new("error: please choose a valid match"));
            // The rest of this code depends on a loaded match
            return;
        }

        // Get seconds string for header
        // Matches are 2 minutes and 30 seconds
        // time_left is a whole number
        let time_left_actual = Duration::from_secs((2 * 60) + 30).as_secs() as i32 - Instant::now().duration_since(self.start_times[screen_index]).as_secs() as i32;
        let mut time_left = time_left_actual;

        // Handle Sounds
        // Start!!!
        if time_left_actual == (2 * 60) + 30 {
            self.play_sound(Arc::<PathBuf>::new(self.config.sound_effects[self.config.start_sound].clone()));
        }

        // At 30 seconds left, we need to warn the teams
        if time_left_actual == 30 {
            self.play_sound(Arc::<PathBuf>::new(self.config.sound_effects[self.config.thrity_sec_sound].clone()));
        }

        // Matches are 2 minutes and thirty seconds long, end match after this
        if time_left_actual == 0 {
            self.play_sound(Arc::<PathBuf>::new(self.config.sound_effects[self.config.end_sound].clone()));
        }

        if time_left_actual <= 0 {
            time_left = 0;
        }

        // We want time for the sound to play and for people to realize the game is over,
        // We'll use a 3 second buffer
        if time_left_actual <= -3 {
            self.config.timer_screens[screen_index].timer_state = TimerState::GameOver;
        }

        // Make sure its 0:03 not 0:3, add leading zero
        let mut seconds = (time_left % 60).to_string();
        if seconds.len() == 1 {
            seconds = format!("{}{}", "0", seconds);
        }
        let time = format!("{}:{}", time_left / 60, seconds); // this should be minutes:seconds

        // Print Time and teams
        let available_width = ui.available_width();
        let available_height = ui.available_height();
        
        // Calculate responsive sizes based on screen dimensions
        let heading_size = (available_height * 0.12).min(available_width * 0.08).max(40.0);
        let number_size = heading_size * 0.85;
        let time_size = (available_height * 0.20).min(available_width * 0.12).max(60.0);
        
        // Use 3-column grid with proper spacing
        egui::Grid::new("timer")
            .min_col_width(available_width / 3.0)
            .max_col_width(available_width / 3.0)
            .spacing([0.0, 0.0])
            .show(ui, |ui| {
                // Team 1 Column
                ui.vertical_centered(|ui| {
                    ui.add_space(available_height * 0.05);
                    ui.label(
                        egui::RichText::new(&self.config.matches[self.config.timer_screens[screen_index].current_match].team_1.name)
                            .size(heading_size)
                            .strong()
                    );
                    ui.add_space(5.0);
                    ui.label(
                        egui::RichText::new(&self.config.matches[self.config.timer_screens[screen_index].current_match].team_1.number)
                            .size(number_size)
                    );
                });
                
                // Timer Column (Center)
                ui.vertical_centered(|ui| {
                    if true {
                        let left  = time.chars().nth(0).unwrap_or('0');
                        let mid   = time.chars().nth(2).unwrap_or('0');
                        let right = time.chars().nth(3).unwrap_or('0');

                        // Calculate scale to fit the center column while maintaining aspect ratio
                        let digit_width = 650.0 + 470.0 + 480.0;
                        let digit_height = 1200.0;
                        
                        let column_width = ui.available_width();
                        let scale_by_width = (column_width * 0.95) / digit_width;
                        let scale_by_height = (available_height * 0.7) / digit_height;
                        let scale = scale_by_width.min(scale_by_height).max(0.1);

                        ui.horizontal(|ui| {
                            // Left digit (0-2)
                            let left_img = match left {
                                '0' => egui::Image::new(egui::include_image!("assets/brick_digits/0-left.png")),
                                '1' => egui::Image::new(egui::include_image!("assets/brick_digits/1-left.png")),
                                '2' => egui::Image::new(egui::include_image!("assets/brick_digits/2-left.png")),
                                _   => egui::Image::new(egui::include_image!("assets/brick_digits/0-left.png")),
                            };

                            // Middle digit (0-5)
                            let mid_img = match mid {
                                '0' => egui::Image::new(egui::include_image!("assets/brick_digits/0-mid.png")),
                                '1' => egui::Image::new(egui::include_image!("assets/brick_digits/1-mid.png")),
                                '2' => egui::Image::new(egui::include_image!("assets/brick_digits/2-mid.png")),
                                '3' => egui::Image::new(egui::include_image!("assets/brick_digits/3-mid.png")),
                                '4' => egui::Image::new(egui::include_image!("assets/brick_digits/4-mid.png")),
                                '5' => egui::Image::new(egui::include_image!("assets/brick_digits/5-mid.png")),
                                _   => egui::Image::new(egui::include_image!("assets/brick_digits/0-mid.png")),
                            };

                            // Right digit (0-9)
                            let right_img = match right {
                                '0' => egui::Image::new(egui::include_image!("assets/brick_digits/0-right.png")),
                                '1' => egui::Image::new(egui::include_image!("assets/brick_digits/1-right.png")),
                                '2' => egui::Image::new(egui::include_image!("assets/brick_digits/2-right.png")),
                                '3' => egui::Image::new(egui::include_image!("assets/brick_digits/3-right.png")),
                                '4' => egui::Image::new(egui::include_image!("assets/brick_digits/4-right.png")),
                                '5' => egui::Image::new(egui::include_image!("assets/brick_digits/5-right.png")),
                                '6' => egui::Image::new(egui::include_image!("assets/brick_digits/6-right.png")),
                                '7' => egui::Image::new(egui::include_image!("assets/brick_digits/7-right.png")),
                                '8' => egui::Image::new(egui::include_image!("assets/brick_digits/8-right.png")),
                                '9' => egui::Image::new(egui::include_image!("assets/brick_digits/9-right.png")),
                                _   => egui::Image::new(egui::include_image!("assets/brick_digits/0-right.png")),
                            };
                            left_img.fit_to_original_size(scale).ui(ui);
                            mid_img.fit_to_original_size(scale).ui(ui);
                            right_img.fit_to_original_size(scale).ui(ui);
                        });
                    } else {
                        // Text-based timer
                        ui.add_space(available_height * 0.3);
                        ui.label(
                            egui::RichText::new(time)
                                .size(time_size)
                                .strong()
                                .monospace()
                        );
                    }
                });
                
                // Team 2 Column
                ui.vertical_centered(|ui| {
                    ui.add_space(available_height * 0.05);
                    ui.label(
                        egui::RichText::new(&self.config.matches[self.config.timer_screens[screen_index].current_match].team_2.name)
                            .size(heading_size)
                            .strong()
                    );
                    ui.add_space(5.0);
                    ui.label(
                        egui::RichText::new(&self.config.matches[self.config.timer_screens[screen_index].current_match].team_2.number)
                            .size(number_size)
                    );
                });
            });
    }

    fn show_match_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Match Setup Menu");
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.separator();

            // Enumeration is for IDs. Grids don't have unique IDs so we have to implement it ourselves.
            for (i, m) in (&mut self.config.matches).iter_mut().enumerate() {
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
                    ui.add( egui::TextEdit::singleline(&mut self.config.match_buf.team_1.name));
                    ui.add( egui::TextEdit::singleline(&mut self.config.match_buf.team_1.number));
                    ui.end_row();

                    ui.add( egui::TextEdit::singleline(&mut self.config.match_buf.team_2.name));
                    ui.add( egui::TextEdit::singleline(&mut self.config.match_buf.team_2.number));
                    ui.end_row();
                    if ui.button("Submit").clicked() {
                        // Cloning is fine here because it should only be run once when clicked, not every repaint
                        self.config.matches.push(self.config.match_buf.clone());
                    }
                });
        });
    }

    fn show_screen_setup_ui(&mut self, ui: &mut egui::Ui) {
        let width: f32 = ui.available_width() / (self.config.timer_screens.len() + 1) as f32;
        egui::Grid::new("screen_setup")
            .show(ui, |ui| {
                for i in 0..self.config.timer_screens.len() {
                    ui.vertical(|ui| {
                        ui.set_min_width(width);
                        egui::Frame::new()
                            .outer_margin(vec2(50.0, 50.0))
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new(format!("Screen {}", i)));
                            });
                        
                            if ui.button("Start").clicked() {
                                self.start_timer(i);
                                self.config.timer_screens[i].timer_state = TimerState::Game;
                            }

                            if ui.button("PreMatch").clicked() {
                                self.config.timer_screens[i].current_match = self.config.timer_screens[i].next_game_buf;
                                self.config.timer_screens[i].timer_state = TimerState::PreMatch;
                            }
                            egui::ComboBox::from_id_salt(i)
                                .selected_text(format!("Next match is {}", self.config.timer_screens[i].next_game_buf))
                                .show_ui(ui, |ui| {
                                    for (m_index, _m) in self.config.matches.iter().enumerate() {
                                        ui.selectable_value(&mut self.config.timer_screens[i].next_game_buf, m_index, format!("Match {}",m_index.to_string()));
                                    }
                                });

                            if ui.button("Delete").clicked() {
                                let _ = self.config.timer_screens.remove(i);
                                let _ = self.start_times.remove(i);
                            }
                    });
                    if (i + 1) % 3 == 0 {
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
                self.config.timer_screens.push(TimerScreenData::default());
                self.start_times.push(Instant::now());
        }
    }

    fn show_audio_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Audio Settings");

        egui::Grid::new("Sound Changers")
            .show(ui, |ui| {
                egui::ComboBox::from_id_salt(1)
                    .selected_text(format!("The start sound is {}", Self::path_buf_sanitizer(&self.config.sound_effects[self.config.start_sound])))
                    .show_ui(ui, |ui| {
                        for (audio_index, audio_path) in self.config.sound_effects.iter().enumerate() {
                            ui.selectable_value(&mut self.config.start_sound, audio_index, Self::path_buf_sanitizer(audio_path));
                        }
                    });

                egui::ComboBox::from_id_salt(2)
                    .selected_text(format!("The thirty second warning sound is {}", Self::path_buf_sanitizer(&self.config.sound_effects[self.config.thrity_sec_sound])))
                    .show_ui(ui, |ui| {
                        for (audio_index, audio_path) in self.config.sound_effects.iter().enumerate() {
                            ui.selectable_value(&mut self.config.thrity_sec_sound, audio_index, Self::path_buf_sanitizer(audio_path));
                        }
                    });

                egui::ComboBox::from_id_salt(3)
                    .selected_text(format!("The ending sound is {}", Self::path_buf_sanitizer(&self.config.sound_effects[self.config.end_sound])))
                    .show_ui(ui, |ui| {
                        for (audio_index, audio_path) in self.config.sound_effects.iter().enumerate() {
                            ui.selectable_value(&mut self.config.end_sound, audio_index, Self::path_buf_sanitizer(audio_path));
                        }
                    });
            });

        for effect in self.config.sound_effects.clone().iter() {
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
        for i in 0..self.config.timer_screens.len() {
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of(i), 
                egui::ViewportBuilder::default()
                        .with_title("rs-fll timer"),
                |_ui, _class| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    match self.config.timer_screens[i].timer_state {
                        TimerState::PreMatch   => todo!(),
                        TimerState::Game       => {self.show_timer_ui(ui, i); ctx.request_repaint_after_secs(1.0);},
                        TimerState::GameOver   => todo!(),
                        TimerState::Interrim   => todo!(),
                    }
                });
            });
        }
        
        egui::CentralPanel::default().show(ctx, |ui| {

            // Handle the topbar
            egui::MenuBar::new().ui(ui, |ui| {
                if ui.button("Save Data").clicked() {
                    let conf = self.config.clone();
                    confy::store("rs-fll", None, conf).unwrap();
                }
                if ui.button("Load Data").clicked() {
                    self.config = confy::load("rs-fll", None).unwrap();
                }
                if ui.button("Matches").clicked() {
                    self.config.runner_state = RunnerState::MatchSetup;
                }
                if ui.button("Screen").clicked() {
                    self.config.runner_state = RunnerState::ScreenSetupRun;
                }
                if ui.button("Audio").clicked() {
                    self.config.runner_state = RunnerState::AudioSetup;
                }
            });

            
            match self.config.runner_state {
                RunnerState::MatchSetup     => self.show_match_setup_ui(ui),
                RunnerState::ScreenSetupRun => self.show_screen_setup_ui(ui),
                RunnerState::AudioSetup     => self.show_audio_setup_ui(ui),
            }

        });
    }
}