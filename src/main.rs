use eframe::egui::{self, vec2, Align2, Color32, CornerRadius, FontFamily, FontId, Rect, Stroke, pos2};
use serde::{Serialize, Deserialize};
 
use std::{
    fs::{self, File}, path::PathBuf, sync::{Arc, atomic::{AtomicBool, Ordering}}, thread, time::{Duration, Instant}
};
 
// FIRST brand colors
const FIRST_BLUE: Color32 = Color32::from_rgb(0x00, 0x66, 0xB3);
const FIRST_RED:  Color32 = Color32::from_rgb(0xED, 0x1C, 0x24);
const FIRST_GRAY: Color32 = Color32::from_rgb(0x9A, 0x98, 0x9A);
const NEAR_BLACK: Color32 = Color32::from_rgb(0x12, 0x12, 0x14);
const PANEL_DARK: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x22);
// Not a FIRST brand color, only used for the thirty second warning
const WARNING_YELLOW: Color32 = Color32::from_rgb(0xFF, 0xC8, 0x00);
 
// Matches are 2 minutes and 30 seconds
const MATCH_SECS: i32 = (2 * 60) + 30;
 
// Set to true to show the timer with the brick digit images instead of text
const USE_BRICK_DIGITS: bool = true;
 
fn set_first_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = NEAR_BLACK;
    visuals.window_fill = PANEL_DARK;
    visuals.extreme_bg_color = Color32::BLACK; // text edit background
    visuals.faint_bg_color = PANEL_DARK;
    visuals.selection.bg_fill = FIRST_BLUE;
    visuals.selection.stroke = Stroke::new(1.0_f32, Color32::WHITE);
    visuals.hyperlink_color = FIRST_BLUE;
 
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, FIRST_BLUE); // separators
    visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(225);
 
    for (widget, fill, border) in [
        (&mut visuals.widgets.inactive, PANEL_DARK, FIRST_GRAY),
        (&mut visuals.widgets.hovered, FIRST_BLUE, Color32::WHITE),
        (&mut visuals.widgets.active, FIRST_RED, Color32::WHITE),
        (&mut visuals.widgets.open, FIRST_BLUE, FIRST_GRAY),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill; // buttons use this one
        widget.bg_stroke = Stroke::new(1.0_f32, border);
        widget.fg_stroke.color = Color32::WHITE;
        widget.corner_radius = CornerRadius::same(3);
    }
 
    // Stay dark even if the computer is in light mode
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, visuals);
 
    // Bigger text and click targets, this gets used in a hurry at events
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.spacing.item_spacing = vec2(10.0, 10.0);
        style.spacing.button_padding = vec2(14.0, 7.0);
        style.spacing.interact_size.y = 30.0;
        for (text_style, font) in style.text_styles.iter_mut() {
            font.size = match text_style {
                egui::TextStyle::Heading => 24.0,
                egui::TextStyle::Small => 12.0,
                _ => 16.0,
            };
        }
    });
}
 
// Draws one line of text centered in rect, shrinking it if it's too wide
fn fit_text(painter: &egui::Painter, rect: Rect, text: &str, size: f32, family: FontFamily, color: Color32) {
    let max_width = rect.width() * 0.92;
    let mut font = FontId::new(size.max(1.0), family);
    let width = painter.layout_no_wrap(text.to_owned(), font.clone(), color).size().x;
    if width > max_width {
        font.size *= max_width / width;
    }
    painter.text(rect.center(), Align2::CENTER_CENTER, text, font, color);
}
 
fn band(rect: Rect, top: f32, bottom: f32) -> Rect {
    Rect::from_min_max(
        pos2(rect.left(), rect.top() + rect.height() * top),
        pos2(rect.right(), rect.top() + rect.height() * bottom),
    )
}
 
fn paint_brick_background(ui: &mut egui::Ui, rect: Rect) {
    let image = egui::Image::new(egui::include_image!("assets/brick_digits/brick-background.jpg"));
    // None while loading, or if the picture can't be decoded
    let Some(size) = image.load_and_calc_size(ui, vec2(1000.0, 1000.0)) else {
        return;
    };
    let image_aspect = size.x / size.y;
    let rect_aspect = rect.width() / rect.height();
    // The part of the picture to show, as a fraction of its width and height
    let shown = if image_aspect > rect_aspect {
        vec2(rect_aspect / image_aspect, 1.0)
    } else {
        vec2(1.0, image_aspect / rect_aspect)
    };
    image.uv(Rect::from_center_size(pos2(0.5, 0.5), shown)).paint_at(ui, rect);
}

fn paint_brick_digits(ui: &mut egui::Ui, rect: Rect, time: &str) {
    let left  = time.chars().nth(0).unwrap_or('0');
    let mid   = time.chars().nth(2).unwrap_or('0');
    let right = time.chars().nth(3).unwrap_or('0');
 
    // Left digit (0-2)
    let left_img = match left {
        '1' => egui::include_image!("assets/brick_digits/1-left.png"),
        '2' => egui::include_image!("assets/brick_digits/2-left.png"),
        _   => egui::include_image!("assets/brick_digits/0-left.png"),
    };
 
    // Middle digit (0-5)
    let mid_img = match mid {
        '1' => egui::include_image!("assets/brick_digits/1-mid.png"),
        '2' => egui::include_image!("assets/brick_digits/2-mid.png"),
        '3' => egui::include_image!("assets/brick_digits/3-mid.png"),
        '4' => egui::include_image!("assets/brick_digits/4-mid.png"),
        '5' => egui::include_image!("assets/brick_digits/5-mid.png"),
        _   => egui::include_image!("assets/brick_digits/0-mid.png"),
    };
 
    // Right digit (0-9)
    let right_img = match right {
        '1' => egui::include_image!("assets/brick_digits/1-right.png"),
        '2' => egui::include_image!("assets/brick_digits/2-right.png"),
        '3' => egui::include_image!("assets/brick_digits/3-right.png"),
        '4' => egui::include_image!("assets/brick_digits/4-right.png"),
        '5' => egui::include_image!("assets/brick_digits/5-right.png"),
        '6' => egui::include_image!("assets/brick_digits/6-right.png"),
        '7' => egui::include_image!("assets/brick_digits/7-right.png"),
        '8' => egui::include_image!("assets/brick_digits/8-right.png"),
        '9' => egui::include_image!("assets/brick_digits/9-right.png"),
        _   => egui::include_image!("assets/brick_digits/0-right.png"),
    };
 
    // Scale to fit the timer box while keeping the aspect ratio
    let widths = [650.0, 470.0, 480.0];
    let scale = (rect.width() * 0.95 / 1600.0).min(rect.height() * 0.95 / 1200.0);
    let mut x = rect.center().x - 800.0 * scale;
    for (source, width) in [left_img, mid_img, right_img].into_iter().zip(widths) {
        let size = vec2(width, 1200.0) * scale;
        let digit_rect = Rect::from_min_size(pos2(x, rect.center().y - size.y / 2.0), size);
        egui::Image::new(source).paint_at(ui, digit_rect);
        x += size.x;
    }
}
 
// A boxed section on the setup screens
fn card<R>(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::group(ui.style())
        .fill(PANEL_DARK)
        .inner_margin(14.0)
        .show(ui, add_contents)
        .inner
}
 
// The main action buttons are filled with a color
fn color_button(text: &str, fill: Color32) -> egui::Button<'_> {
    egui::Button::new(egui::RichText::new(text).color(Color32::WHITE).strong()).fill(fill)
}
 
// One alliance's name and number fields
fn team_row(ui: &mut egui::Ui, label: &str, color: Color32, team: &mut Team, can_clear: bool) {
    ui.label(egui::RichText::new(label).color(color).strong());
    ui.add_sized([280.0, 30.0], egui::TextEdit::singleline(&mut team.name).hint_text("Team name"));
    ui.add_sized([160.0, 30.0], egui::TextEdit::singleline(&mut team.number).hint_text("Team number"));
    if can_clear && ui.button("Clear").clicked() {
        *team = Team::default();
    }
    ui.end_row();
}
 
fn match_title(matches: &[Match], index: usize) -> String {
    match matches.get(index) {
        Some(m) => format!("Match {}: {} vs {}", index + 1, m.team_1.name, m.team_2.name),
        None => format!("Match {} (missing)", index + 1),
    }
}
 
// With no top bar, the timer window needs its own controls:
// drag to move it, double click or F11 to toggle full screen, Esc to leave full screen
fn timer_window_controls(ui: &mut egui::Ui) {
    let response = ui.interact(ui.max_rect(), ui.id().with("window_controls"), egui::Sense::click_and_drag());
    let ctx = ui.ctx();
    let fullscreen = ctx.input(|input| input.viewport().fullscreen.unwrap_or(false));
    let (f11, escape) = ctx.input(|input| (input.key_pressed(egui::Key::F11), input.key_pressed(egui::Key::Escape)));

    // Full screen fills whichever monitor the window is currently on
    if response.double_clicked() || f11 {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fullscreen));
    } else if escape && fullscreen {
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
    } else if response.drag_started_by(egui::PointerButton::Primary) && !fullscreen {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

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
    // Stopped part way through, the clock is frozen
    Stopped,
}
 
impl Default for TimerState {
    fn default() -> Self {
        TimerState::PreMatch // This should be "Interrim", but I'm testing
    }
}
 
#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
enum RunnerState {
    MatchSetup,
    ScreenSetupRun,
    EffectsSetup,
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
    // Set to true to cut off the sound that's currently playing
    sound_stop:       Arc<AtomicBool>,
    start_times:   Vec<Instant>,
    // Seconds left at the last repaint, so each sound plays exactly once
    last_secs_left: Vec<i32>,
}
 
impl Default for FLLRunner {
    // Default to one screen
    fn default() -> Self {
        let mut runner = Self {
            config: confy::load("rs-fll", None).unwrap(), // There shouldn't be a possible error route
            start_times: Vec::new(),
            last_secs_left: Vec::new(),
            sound_stop:       Arc::default(),
        };
        runner.sync_timers();
        runner
    }
}
 
impl FLLRunner {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        set_first_theme(&cc.egui_ctx);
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
 
    // Turns a sound's path into a readable name: no folders, no extension, no underscores.
    // file_stem handles both / and \ on Windows
    fn path_buf_sanitizer(path: &PathBuf) -> String {
        path.file_stem()
            .map(|name| name.to_string_lossy().replace("_", " "))
            .unwrap_or_else(|| "unnamed sound".to_string())
    }
 
    fn stop_sound(&self) {
        self.sound_stop.store(true, Ordering::Relaxed);
    }
 
    // Usage: Self::play_sound(self.sound_effects[self.start_sound]);
    // Cuts off whatever is already playing
    fn play_sound(&mut self, sound_path: Arc<PathBuf>) {
        self.stop_sound();
        let stop = Arc::new(AtomicBool::new(false));
        self.sound_stop = stop.clone();
 
        thread::spawn(move || {
            let sound_file = File::open(sound_path.as_path()).unwrap();
 
            let stream_handle = rodio::OutputStreamBuilder::open_default_stream().unwrap();
            let sink = rodio::Sink::connect_new(stream_handle.mixer());
 
            sink.append(rodio::Decoder::try_from(sound_file).unwrap());
 
            // Dropping the sink at the end of this thread stops the audio
            while !sink.empty() && !stop.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(20));
            }
        });
    }
 
    // Keep one timer per screen, a loaded config can have any number of screens
    fn sync_timers(&mut self) {
        let count = self.config.timer_screens.len();
        self.start_times.resize(count, Instant::now());
        self.last_secs_left.resize(count, MATCH_SECS);
    }
 
    fn start_timer(&mut self, screen_index: usize) {
        self.start_times[screen_index] = Instant::now();
        self.last_secs_left[screen_index] = MATCH_SECS;
        // Start!!!
        self.play_sound(Arc::<PathBuf>::new(self.config.sound_effects[self.config.start_sound].clone()));
    }
 
    fn seconds_left(&self, screen_index: usize) -> i32 {
        MATCH_SECS - self.start_times[screen_index].elapsed().as_secs() as i32
    }
 
    // End the match early: freeze the clock and sound the end signal
    fn stop_match(&mut self, screen_index: usize) {
        self.last_secs_left[screen_index] = self.seconds_left(screen_index).max(0);
        self.config.timer_screens[screen_index].timer_state = TimerState::Stopped;
        self.play_sound(Arc::<PathBuf>::new(self.config.sound_effects[self.config.end_sound].clone()));
    }
 
    // Throw the match away and get ready to run it again, silently
    fn reset_match(&mut self, screen_index: usize) {
        self.stop_sound();
        self.last_secs_left[screen_index] = MATCH_SECS;
        self.config.timer_screens[screen_index].timer_state = TimerState::PreMatch;
    }
 
    // Counts the match down, handles sounds, and ends the game
    fn tick_timer(&mut self, screen_index: usize) -> i32 {
        // time_left is a whole number, and goes negative after the match
        let time_left = self.seconds_left(screen_index);
        let previous = std::mem::replace(&mut self.last_secs_left[screen_index], time_left);
 
        // At 30 seconds left, we need to warn the teams
        if previous > 30 && time_left <= 30 && time_left > 0 {
            self.play_sound(Arc::<PathBuf>::new(self.config.sound_effects[self.config.thrity_sec_sound].clone()));
        }
 
        // Match is over
        if previous > 0 && time_left <= 0 {
            self.play_sound(Arc::<PathBuf>::new(self.config.sound_effects[self.config.end_sound].clone()));
        }
 
        // We want time for the sound to play and for people to realize the game is over,
        // We'll use a 3 second buffer
        if time_left <= -3 {
            self.config.timer_screens[screen_index].timer_state = TimerState::GameOver;
        }
 
        time_left.max(0)
    }
 
    // All three timer states share one layout: header, status, and the score bar
    fn show_timer_ui(&mut self, ui: &mut egui::Ui, screen_index: usize) {
        let state = self.config.timer_screens[screen_index].timer_state;
        let seconds_left = match state {
            TimerState::PreMatch => MATCH_SECS,
            TimerState::Game     => self.tick_timer(screen_index),
            TimerState::GameOver => 0,
            TimerState::Stopped  => self.last_secs_left[screen_index].clamp(0, MATCH_SECS),
        };
 
        // Check Preconditions
        let match_index = self.config.timer_screens[screen_index].current_match;
        let Some(current) = self.config.matches.get(match_index) else {
            ui.heading(egui::RichText::new("error: please choose a valid match"));
            // The rest of this code depends on a loaded match
            return;
        };
 
        // Make sure its 0:03 not 0:3, add leading zero
        let time = format!("{}:{:02}", seconds_left / 60, seconds_left % 60);
 
        let final_stretch = matches!(state, TimerState::Game) && seconds_left <= 30 && seconds_left > 0;
        let (status, accent) = match state {
            TimerState::PreMatch => ("GET READY", FIRST_BLUE),
            TimerState::Game if seconds_left == 0 => ("MATCH OVER", FIRST_RED),
            TimerState::Game if final_stretch => ("30 SECONDS LEFT", WARNING_YELLOW),
            TimerState::Game => ("MATCH IN PROGRESS", Color32::WHITE),
            TimerState::GameOver => ("GAME OVER", FIRST_RED),
            TimerState::Stopped => ("MATCH STOPPED", FIRST_RED),
        };
 
        let screen = ui.max_rect();
        let h = screen.height();
        let painter = ui.painter().clone();
        let bold = FontFamily::Proportional;
        painter.rect_filled(screen, CornerRadius::ZERO, NEAR_BLACK);
 
        // Header
        let header = band(screen, 0.0, 0.11);
        painter.rect_filled(header, CornerRadius::ZERO, Color32::WHITE);
        let (header_left, header_right) = header.split_left_right_at_fraction(0.5);
        fit_text(&painter, header_left, &format!("MCQ Field {}", screen_index + 1), h * 0.055, bold.clone(), NEAR_BLACK);
        fit_text(&painter, header_right, &format!("MATCH {} of {}", match_index + 1, self.config.matches.len()),
            h * 0.055, bold.clone(), NEAR_BLACK);
 
        // Status in the middle of the screen
        fit_text(&painter, band(screen, 0.15, 0.46), status, h * 0.13, bold.clone(), accent);
 
        // Match progress bar, sits right on top of the score bar
        let progress = band(screen, 0.50, 0.525);
        painter.rect_filled(progress, CornerRadius::ZERO, PANEL_DARK);
        let elapsed = (MATCH_SECS - seconds_left) as f32 / MATCH_SECS as f32;
        let mut filled = progress;
        filled.set_width(progress.width() * elapsed);
        let progress_color = if final_stretch { WARNING_YELLOW } else if seconds_left == 0 { FIRST_RED } else { Color32::WHITE };
        painter.rect_filled(filled, CornerRadius::ZERO, progress_color);
 
        // Score bar: red team | timer | blue team
        let bar = band(screen, 0.525, 1.0);
        let side = bar.width() * 0.31;
        let red   = Rect::from_min_max(bar.min, pos2(bar.left() + side, bar.bottom()));
        let blue  = Rect::from_min_max(pos2(bar.right() - side, bar.top()), bar.max);
        let clock = Rect::from_min_max(pos2(red.right(), bar.top()), pos2(blue.left(), bar.bottom()));
 
        for (rect, color, team) in [(red, FIRST_RED, &current.team_1), (blue, FIRST_BLUE, &current.team_2)] {
            painter.rect_filled(rect, CornerRadius::ZERO, color);
            fit_text(&painter, band(rect, 0.10, 0.60), &team.number, h * 0.17, bold.clone(), Color32::WHITE);
            painter.hline(rect.shrink(rect.width() * 0.08).x_range(), band(rect, 0.0, 0.64).bottom(),
                Stroke::new(2.0_f32, Color32::WHITE));
            fit_text(&painter, band(rect, 0.68, 0.92), &team.name, h * 0.065, bold.clone(), Color32::WHITE);
        }
 
        let clock_fill = if final_stretch { WARNING_YELLOW } else { Color32::WHITE };
        painter.rect_filled(clock, CornerRadius::ZERO, clock_fill);
        if USE_BRICK_DIGITS {
            paint_brick_background(ui, clock);
            paint_brick_digits(ui, clock, &time);
            // The picture covers the yellow fill, so show the warning as a border
            if final_stretch {
                painter.rect_stroke(clock, CornerRadius::ZERO, Stroke::new(h * 0.012, WARNING_YELLOW), egui::StrokeKind::Inside);
            }
        } else {
            let clock_color = if seconds_left == 0 { FIRST_RED } else { NEAR_BLACK };
            fit_text(&painter, clock, &time, h * 0.26, FontFamily::Monospace, clock_color);
        }
    }
 
    fn show_match_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Matches");
        ui.label("Edit teams directly. Changes show on the timer screens right away.");
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            for (i, m) in self.config.matches.iter_mut().enumerate() {
                // Grids don't have unique IDs so we have to implement it ourselves.
                ui.push_id(i, |ui| {
                    card(ui, |ui| {
                        ui.strong(format!("Match {}", i + 1));
                        egui::Grid::new("teams").num_columns(4).show(ui, |ui| {
                            team_row(ui, "RED", FIRST_RED, &mut m.team_1, true);
                            team_row(ui, "BLUE", FIRST_BLUE, &mut m.team_2, true);
                        });
                    });
                });
            }
 
            ui.add_space(8.0);
            ui.heading("Add a match");
            card(ui, |ui| {
                egui::Grid::new("new_match").num_columns(4).show(ui, |ui| {
                    team_row(ui, "RED", FIRST_RED, &mut self.config.match_buf.team_1, false);
                    team_row(ui, "BLUE", FIRST_BLUE, &mut self.config.match_buf.team_2, false);
                });
                if ui.add(color_button("+ Add match", FIRST_BLUE)).clicked() {
                    // Cloning is fine here because it should only be run once when clicked, not every repaint
                    self.config.matches.push(self.config.match_buf.clone());
                }
            });
        });
    }
 
    fn show_screen_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Timer screens");
        ui.label("Pick the next match, load it onto the screen, then start.");
 
        let mut delete: Option<usize> = None;
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                for i in 0..self.config.timer_screens.len() {
                    ui.push_id(i, |ui| {
                        ui.vertical(|ui| {
                            card(ui, |ui| {
                                ui.set_width(360.0);
                                if self.show_screen_card(ui, i) {
                                    delete = Some(i);
                                }
                            });
                        });
                    });
                }
            });
 
            if ui.add(color_button("+ Add screen", FIRST_BLUE)).clicked() {
                // This initializes everything and increments the number of screens
                // Shows how not-architected this was lol
                self.config.timer_screens.push(TimerScreenData::default());
                self.sync_timers();
            }
        });
 
        if let Some(i) = delete {
            self.config.timer_screens.remove(i);
            self.start_times.remove(i);
            self.last_secs_left.remove(i);
        }
    }
 
    // Controls for one timer screen. Returns true if it should be removed
    fn show_screen_card(&mut self, ui: &mut egui::Ui, i: usize) -> bool {
        let screen = self.config.timer_screens[i];
        let running = matches!(screen.timer_state, TimerState::Game);
        let clock = |secs: i32| format!("{}:{:02}", secs.max(0) / 60, secs.max(0) % 60);
        let (status, color) = match screen.timer_state {
            TimerState::PreMatch => ("Ready".to_string(), FIRST_BLUE),
            TimerState::Game     => (format!("Running  {}", clock(self.seconds_left(i))), WARNING_YELLOW),
            TimerState::Stopped  => (format!("Stopped at {}", clock(self.last_secs_left[i])), FIRST_RED),
            TimerState::GameOver => ("Game over".to_string(), FIRST_GRAY),
        };
 
        ui.horizontal(|ui| {
            ui.heading(format!("Screen {}", i + 1));
            ui.label(egui::RichText::new(status).color(color).strong());
        });
        ui.label("On screen now");
        ui.strong(match_title(&self.config.matches, screen.current_match));
        ui.separator();
 
        ui.label("Next match");
        egui::ComboBox::from_id_salt("next_match")
            .width(340.0)
            .truncate()
            .selected_text(match_title(&self.config.matches, screen.next_game_buf))
            .show_ui(ui, |ui| {
                for m_index in 0..self.config.matches.len() {
                    ui.selectable_value(&mut self.config.timer_screens[i].next_game_buf, m_index,
                        match_title(&self.config.matches, m_index));
                }
            });
        if ui.add_enabled(!running, egui::Button::new("Load next match")).clicked() {
            self.config.timer_screens[i].current_match = self.config.timer_screens[i].next_game_buf;
            self.reset_match(i);
            self.config.timer_screens[i].next_game_buf = self.config.timer_screens[i].current_match + 1;
        }
        ui.separator();
 
        ui.horizontal(|ui| {
            // Only a loaded match can start, so a running or finished one isn't restarted by accident
            let ready = matches!(self.config.timer_screens[i].timer_state, TimerState::PreMatch);
            if ui.add_enabled(ready, color_button("Start match", FIRST_BLUE)).clicked() {
                self.start_timer(i);
                self.config.timer_screens[i].timer_state = TimerState::Game;
            }
            let can_stop = running && self.seconds_left(i) > 0;
            if ui.add_enabled(can_stop, color_button("Stop match", FIRST_RED)).clicked() {
                self.stop_match(i);
            }
            let can_reset = !matches!(self.config.timer_screens[i].timer_state, TimerState::PreMatch);
            if ui.add_enabled(can_reset, egui::Button::new("Reset")).clicked() {
                self.reset_match(i);
            }
        });
 
        ui.add_space(6.0);
        ui.add_enabled(!running, egui::Button::new("Remove screen")).clicked()
    }
 
    fn show_effects_setup_ui(&mut self, ui: &mut egui::Ui) {
        ui.heading("Sound-Effects");
 
        // Copies so we can edit the choices and play sounds while reading the list
        let effects = self.config.sound_effects.clone();
        let name = |index: usize| effects.get(index).map(Self::path_buf_sanitizer).unwrap_or_else(|| "none".to_string());
        let mut to_play: Option<usize> = None;
 
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            card(ui, |ui| {
                ui.strong("Match cues");
                egui::Grid::new("cues").num_columns(3).spacing([20.0, 12.0]).show(ui, |ui| {
                    for (label, choice) in [
                        ("Match start", &mut self.config.start_sound),
                        ("30 second warning", &mut self.config.thrity_sec_sound),
                        ("Match end / stop", &mut self.config.end_sound),
                    ] {
                        ui.label(label);
                        egui::ComboBox::from_id_salt(label)
                            .width(280.0)
                            .selected_text(name(*choice))
                            .show_ui(ui, |ui| {
                                for index in 0..effects.len() {
                                    ui.selectable_value(choice, index, name(index));
                                }
                            });
                        if ui.button("Test").clicked() {
                            to_play = Some(*choice);
                        }
                        ui.end_row();
                    }
                });
            });
 
            card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.strong("Sound library");
                    if ui.add(color_button("Stop sound", FIRST_RED)).clicked() {
                        self.stop_sound();
                    }
                });
                egui::Grid::new("library").num_columns(2).striped(true).spacing([20.0, 8.0]).show(ui, |ui| {
                    for index in 0..effects.len() {
                        if ui.button("Play").clicked() {
                            to_play = Some(index);
                        }
                        ui.label(name(index));
                        ui.end_row();
                    }
                });
            });
        });
 
        if let Some(path) = to_play.and_then(|index| effects.get(index)) {
            self.play_sound(Arc::new(path.clone()));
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
                    .with_title(format!("rs-fll timer - Screen {}", i + 1))
                    .with_decorations(false) // no top bar or border
                    .with_taskbar(false),
                |_ui, _class| {
                egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                    self.show_timer_ui(ui, i);
                    timer_window_controls(ui);
                });
                if matches!(self.config.timer_screens[i].timer_state, TimerState::Game) {
                    ctx.request_repaint_after(Duration::from_millis(100));
                }
            });
        }
        
        // Keep the status clocks on the Screens page counting
        if self.config.timer_screens.iter().any(|s| matches!(s.timer_state, TimerState::Game)) {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
 
        egui::CentralPanel::default().show(ctx, |ui| {
 
            // Handle the topbar
            ui.horizontal(|ui| {
                for (label, tab) in [
                    ("Matches", RunnerState::MatchSetup),
                    ("Screens", RunnerState::ScreenSetupRun),
                    ("Sound-Effects", RunnerState::EffectsSetup),
                ] {
                    let selected = std::mem::discriminant(&self.config.runner_state) == std::mem::discriminant(&tab);
                    if ui.selectable_label(selected, egui::RichText::new(label).size(18.0).strong()).clicked() {
                        self.config.runner_state = tab;
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Load data").clicked() {
                        match confy::load("rs-fll", None) {
                            Ok(conf) => { self.config = conf; println!("Load data successful"); },
                            Err(_) => { println!("Load data err"); },
                        };

                        self.sync_timers();
                    }
                    if ui.button("Save data").clicked() {
                        let conf = self.config.clone();
                        confy::store("rs-fll", None, conf).unwrap_or_else(|_| {
                            println!("Save data err");
                        });
                    }
                });
            });
            ui.separator();
 
            match self.config.runner_state {
                RunnerState::MatchSetup     => self.show_match_setup_ui(ui),
                RunnerState::ScreenSetupRun => self.show_screen_setup_ui(ui),
                RunnerState::EffectsSetup     => self.show_effects_setup_ui(ui),
            }
        });
    }
}