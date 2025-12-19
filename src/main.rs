use eframe::egui::{self, ScrollArea, ViewportBuilder, ViewportId};
use std::time::{Duration, Instant};


fn main() {
    let native_options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_title("rs-fll timer"),
        //     .with_resizable(false) Add these options when released
        //     .with_fullscreen(true)
        //     .with_always_on_top()
        ..<_>::default()
    };
    let _ = eframe::run_native(
        "RS-FLL", 
        native_options, 
        Box::new(|cc| {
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

    extra_screens:   usize, // How many screens you need to run
  
    timer_state:   Vec<TimerState>,  // vec of different screens
    runner_state:  RunnerState,
  
    // I could use an iterator here... I think... but I'm not a nerd
    matches:       Vec<Match>,
    match_buf:     Match,
    current_match: Vec<usize>, // vec of different screens, denotes `matches` index
    
    // This is the index for the combo box to save it
    next_game_buf: Vec<usize>, // vec of different screens, denotes `matches` index
}

impl Default for FLLRunner {
    // Default to one screen
    fn default() -> Self {
        Self {
            timer_start:  vec![Instant::now()],
            extra_screens: 0, // Start off with just 1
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
        }
    }
}

impl FLLRunner {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        catppuccin_egui::set_theme(&cc.egui_ctx, catppuccin_egui::LATTE);
        Self::default()
    }

    fn play_warning_sound(&self) {

    }

    fn start_timer(&mut self, screen_index: usize) {
        self.timer_start[screen_index] = Instant::now();
    }

    fn show_timer_ui(&mut self, ui: &mut egui::Ui, screen_index: usize) {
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
        let time_left = Duration::from_secs((2 * 60) + 30) - Instant::now().duration_since(self.timer_start[screen_index]);
        
        // Make sure its 0:03 not 0:3, add leading zero
        let mut seconds = (time_left.as_secs() % 60).to_string();
        if seconds.len() == 1 {
            seconds = format!("{}{}", "0", seconds);
        }
        let time = format!("{}:{}", time_left.as_secs() / 60, seconds); // this should be minutes:seconds

        ui.horizontal_centered(|ui| {
            egui::Grid::new(1)
                .show(ui, |ui| {
                    ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_1.name));
                    ui.end_row();
                    ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_1.number));
                });
            ui.heading(egui::RichText::new(time));
            egui::Grid::new(2)
                .show(ui, |ui| {
                    ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_1.name));
                    ui.end_row();
                    ui.heading(egui::RichText::new(&self.matches[self.current_match[screen_index]].team_1.number));
                });
        });

        // At 30 seconds left, we need to 
        if time_left.as_secs() <= 29 && 31 <= time_left.as_secs() {
            self.play_warning_sound();
        } 

        // Matches are 2 minutes and thirty seconds long, end match after this
        if time_left.as_secs() <= 0 {
            self.timer_state[screen_index] = TimerState::GameOver;
        }
    }

    fn show_match_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Match Setup Menu");
        ScrollArea::vertical().show(ui, |ui| {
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
                // egui::reset_button(ui, &mut match_buf.team_1, "Reset");
                ui.end_row();

                ui.add( egui::TextEdit::singleline(&mut self.match_buf.team_2.name));
                ui.add( egui::TextEdit::singleline(&mut self.match_buf.team_2.number));
                // egui::reset_button(ui, &mut match_buf.team_2, "Reset");
                ui.end_row();
                if ui.button("Submit").clicked() {
                    // Cloning is fine here because it should only be run once when clicked, not every repaint
                    self.matches.push(self.match_buf.clone());
                }
            });
        });
    }

    fn show_screen_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.columns(self.extra_screens + 1, |columns| {
            let width = columns[0].available_width() / columns.len() as f32;
            for (i, column) in columns.into_iter().enumerate() {
                egui::Frame::new().show(column, |ui| {
                    ui.label(egui::RichText::new("Screen 1").size(width));
                });
                egui::Grid::new(i)
                    .show(column, |column| {
                        if column.button("Start").clicked() {
                            self.start_timer(i);
                            self.timer_state[i] = TimerState::Game;
                        }

                        // Next game stuff, check if combo box buf exists
                        if self.next_game_buf.get(i).is_none() {
                            self.next_game_buf[i] = 0;
                        }
                        if column.button("PreMatch").clicked() {
                            self.current_match[i] = self.next_game_buf[i];
                            self.timer_state[i] = TimerState::PreMatch;
                        }
                        egui::ComboBox::from_label("Select one!")
                            .selected_text(format!("{:?}", self.next_game_buf[i]))
                            .show_ui(column, |column| {
                                for (m_index, _m) in self.matches.iter().enumerate() {
                                    column.selectable_value(&mut self.next_game_buf[i], m_index, m_index.to_string());
                                }
                            }
                        );
                    });
            }
        });
    }

    fn show_audio_setup_ui(&mut self, ui: &mut egui::Ui) {

    }
}

impl eframe::App for FLLRunner {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        
        // For the main timer screen
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                match self.timer_state[0] {
                    TimerState::PreMatch   => todo!(),
                    TimerState::Game       => {self.show_timer_ui(ui, 0); ctx.request_repaint();},
                    TimerState::GameOver   => todo!(),
                    TimerState::Interrim   => todo!(),
                }
            });
        });

        // For extra timer screens
        for i in 1..(self.extra_screens) {
            ctx.show_viewport_immediate(
                ViewportId::from_hash_of(i), 
                ViewportBuilder::default(), 
                |ui, class| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        match self.timer_state[i] {
                            TimerState::PreMatch   => todo!(),
                            TimerState::Game       => {self.show_timer_ui(ui, i); ctx.request_repaint();},
                            TimerState::GameOver   => todo!(),
                            TimerState::Interrim   => todo!(),
                        }
                    });
                });
            });
        }

        // This is for the setup screen
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of(2), 
            ViewportBuilder::default()
                .with_always_on_top()
                .with_title("rs-fll setup"),
            |ui, class| {
            egui::CentralPanel::default().show(ctx, |ui| {

                egui::MenuBar::new().ui(ui, |ui| {
                    if ui.button("Matches").clicked() {
                        self.runner_state = RunnerState::MatchSetup;
                    }
                    if ui.button("Screen").clicked() {
                        self.runner_state = RunnerState::ScreenSetupRun;
                    }
                    // ui.menu_button("File", |ui| {});
                });

                match self.runner_state {
                    RunnerState::MatchSetup     => self.show_match_setup_ui(ui),
                    RunnerState::ScreenSetupRun => self.show_screen_setup_ui(ui),
                    RunnerState::AudioSetup     => self.show_audio_setup_ui(ui),
                }

            });
        });
    }
}