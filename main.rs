use macroquad::{audio::*, prelude::*};
use push_the_cheese_rust::{Match, Outcome, Side, Voice, announcement};

const W: f32 = 960.0;
const H: f32 = 540.0;
const RINK_Y: f32 = 300.0;
const START: Rect = Rect::new(337.0, 349.0, 286.0, 59.0);
const SOUND: Rect = Rect::new(803.0, 19.0, 133.0, 39.0);
const INK: Color = color_u8!(22, 23, 28, 255);
const PAPER: Color = color_u8!(252, 233, 189, 255);
const CREAM: Color = color_u8!(255, 244, 209, 255);
const RED_TEAM: Color = color_u8!(250, 110, 100, 255);
const BLUE_TEAM: Color = color_u8!(124, 191, 255, 255);
const GOLD: Color = color_u8!(255, 197, 68, 255);
const CHEESE_DARK: Color = color_u8!(206, 120, 43, 255);
const RED_FLOOR: Color = color_u8!(85, 40, 43, 255);
const BLUE_FLOOR: Color = color_u8!(34, 51, 86, 255);

fn conf() -> Conf {
    Conf {
        window_title: "Push The Cheese 2 | Rust".into(),
        window_width: W as i32,
        window_height: H as i32,
        high_dpi: true,
        ..Default::default()
    }
}

struct Voices {
    clips: Vec<Sound>,
    pending: Option<(f64, Voice)>,
    playing: Option<Voice>,
    enabled: bool,
}

impl Voices {
    async fn load() -> Self {
        let mut bank: &[u8] = include_bytes!("score-audio.pack");
        let mut clips = Vec::new();
        for _ in 0..7 {
            // File order matches Voice. The bank is bundled, not user input.
            let (length, rest) = bank.split_at(4);
            let length = u32::from_le_bytes(length.try_into().unwrap()) as usize;
            let (clip, rest) = rest.split_at(length);
            bank = rest;
            match load_sound_from_bytes(clip).await {
                Ok(sound) => clips.push(sound),
                Err(_) => {
                    clips.clear();
                    break;
                }
            }
        }
        Self {
            enabled: !clips.is_empty(),
            clips,
            pending: None,
            playing: None,
        }
    }

    fn label(&self) -> &'static str {
        if self.clips.is_empty() {
            "NO AUDIO"
        } else if self.enabled {
            "SOUND ON"
        } else {
            "SOUND OFF"
        }
    }

    fn cancel(&mut self) {
        self.pending = None;
        if let Some(voice) = self.playing.take() {
            stop_sound(&self.clips[voice as usize]);
        }
    }

    fn toggle(&mut self) {
        if !self.clips.is_empty() {
            self.enabled = !self.enabled;
        }
        if !self.enabled {
            self.cancel();
        }
    }

    fn play(&mut self, voice: Voice) {
        if let Some(previous) = self.playing.replace(voice) {
            stop_sound(&self.clips[previous as usize]);
        }
        play_sound_once(&self.clips[voice as usize]);
    }

    fn score(&mut self, scores: [u8; 2]) {
        self.cancel();
        if self.enabled {
            let (first, second) = announcement(scores);
            self.play(first);
            self.pending = second.map(|voice| (get_time() + 1.0, voice));
        }
    }

    fn tick(&mut self) {
        if let Some((_, voice)) = self.pending.filter(|(when, _)| get_time() >= *when) {
            self.pending = None;
            self.play(voice);
        }
    }
}

fn camera() -> (Camera2D, f32, Vec2) {
    let size = vec2(screen_width(), screen_height()).max(vec2(1., 1.));
    let scale = (size.x / W).min(size.y / H);
    let offset = (size - vec2(W, H) * scale) / 2.;
    let mut camera = Camera2D::from_display_rect(Rect::new(0., 0., W, H));
    camera.zoom *= vec2(W, H) * scale / size;
    camera.zoom.y = -camera.zoom.y;
    (camera, scale, offset)
}

fn centered(copy: &str, x: f32, y: f32, size: u16, color: Color) {
    let metrics = measure_text(copy, None, size, 1.0);
    draw_text(copy, x - metrics.width / 2., y, size as f32, color);
}

fn box_button(rect: Rect, copy: &str, fill: Color, text: Color, size: u16) {
    draw_rectangle(rect.x + 4., rect.y + 5., rect.w, rect.h, INK);
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 2., INK);
    centered(
        copy,
        rect.center().x,
        rect.center().y + size as f32 * 0.32,
        size,
        text,
    );
}

fn team(side: Side) -> Color {
    match side {
        Side::Red => RED_TEAM,
        Side::Blue => BLUE_TEAM,
    }
}

fn draw_cheese(x: f32, y: f32, scale: f32) {
    let p = |x2, y2| vec2(x + x2 * scale, y + y2 * scale);
    draw_ellipse(
        x + 2. * scale,
        y + 20. * scale,
        65. * scale,
        13. * scale,
        0.,
        INK,
    );
    let a = p(-60., 6.);
    let b = p(56., -58.);
    let c = p(62., 4.);
    let d = p(-60., 29.);
    let e = p(62., 26.);
    draw_triangle(a, c, d, CHEESE_DARK);
    draw_triangle(c, e, d, CHEESE_DARK);
    draw_triangle(a, b, c, GOLD);
    for (from, to) in [(a, b), (b, c), (a, c), (a, d), (d, e), (e, c)] {
        draw_line(from.x, from.y, to.x, to.y, 3. * scale, INK);
    }
    for (hx, hy, r) in [
        (25., -23., 10.),
        (2., -7., 6.),
        (46., -4., 5.),
        (31., 16., 4.),
        (-29., 12., 4.),
    ] {
        let hole = p(hx, hy);
        draw_circle(
            hole.x,
            hole.y,
            r * scale,
            if hy < 0. { CHEESE_DARK } else { INK },
        );
    }
}

fn scoreboard(scores: [u8; 2]) {
    draw_rectangle(0., 0., W, 76., PAPER);
    draw_text("PUSH THE CHEESE 2", 25., 40., 28., INK);
    draw_text(
        concat!("RUST REMAKE  /  v", env!("CARGO_PKG_VERSION")),
        26.,
        61.,
        16.,
        INK,
    );
    centered("FIRST TO 3", 480., 46., 23, INK);
    for (side, center, score) in [(Side::Red, 241., scores[0]), (Side::Blue, 719., scores[1])] {
        let badge = team(side);
        centered(side.label(), center, 119., 28, badge);
        centered(
            ["0", "1", "2", "3"][score as usize],
            center,
            211.,
            98,
            CREAM,
        );
        for i in 0..3 {
            let x = center - 25. + i as f32 * 25.;
            draw_circle_lines(x, 235., 7., 2., badge);
            if i < score {
                draw_circle(x, 235., 5., badge);
            }
        }
    }
}

fn board(game: &Match, displayed_position: f32, last: Option<(Side, f64)>, voices: &Voices) {
    draw_rectangle(0., 76., W / 2., H - 76., RED_FLOOR);
    draw_rectangle(W / 2., 76., W / 2., H - 76., BLUE_FLOOR);
    // Rink markings and centre line are ornamental. The cheese still uses the original goal lines.
    draw_rectangle(19., RINK_Y - 42., W - 38., 102., INK);
    draw_rectangle_lines(21., RINK_Y - 40., W - 42., 98., 2., CREAM);
    draw_line(33., RINK_Y - 38., 33., RINK_Y + 55., 4., RED_TEAM);
    draw_line(927., RINK_Y - 38., 927., RINK_Y + 55., 4., BLUE_TEAM);
    for i in 0..7 {
        let y = RINK_Y - 31. + i as f32 * 12.;
        draw_line(480., y, 480., y + 5., 2., PAPER);
    }
    draw_cheese(480. + displayed_position * 2., RINK_Y + 8., 1.);
    if let Some((side, _)) = last.filter(|(_, until)| *until > get_time()) {
        let text = if side == Side::Red {
            "RED SCORES"
        } else {
            "BLUE SCORES"
        };
        centered(text, 480., 407., 23, team(side));
    }
    centered("TAP LEFT  /  A", 241., 477., 24, CREAM);
    centered("TAP RIGHT  /  L", 719., 477., 24, CREAM);
    centered("PUSH RIGHT  >", 241., 510., 20, RED_TEAM);
    centered("<  PUSH LEFT", 719., 510., 20, BLUE_TEAM);
    scoreboard(game.scores());
    box_button(SOUND, voices.label(), CREAM, INK, 19);
}

fn overlay(winner: Option<Side>) {
    draw_rectangle(0., 76., W, H - 76., color_u8!(15, 15, 20, 188));
    draw_rectangle(230., 110., 514., 352., INK);
    draw_rectangle(222., 102., 514., 352., PAPER);
    draw_rectangle_lines(222., 102., 514., 352., 3., INK);
    let (eyebrow, heading, line1, line2, action, fill) = match winner {
        Some(Side::Red) => (
            "MATCH COMPLETE",
            "RED WINS",
            "Three goals. One victorious cheese.",
            "Switch sides or settle it with a rematch.",
            "PLAY AGAIN",
            RED_TEAM,
        ),
        Some(Side::Blue) => (
            "MATCH COMPLETE",
            "BLUE WINS",
            "Three goals. One victorious cheese.",
            "Switch sides or settle it with a rematch.",
            "PLAY AGAIN",
            BLUE_TEAM,
        ),
        None => (
            "LOCAL TWO-PLAYER",
            "CHEESE RINK",
            "Share a screen. Tap your own side fast.",
            "Push the cheese off the far edge to score.",
            "START MATCH",
            GOLD,
        ),
    };
    centered(eyebrow, 480., 152., 23, INK);
    draw_line(275., 170., 685., 170., 2., INK);
    centered(heading, 480., 232., 55, INK);
    centered(line1, 480., 280., 23, INK);
    centered(line2, 480., 310., 23, INK);
    box_button(START, action, fill, INK, 24);
    centered("OR PRESS ENTER", 480., 434., 17, INK);
}

#[macroquad::main(conf)]
async fn main() {
    // Handle actual touch IDs separately so two players can tap at once.
    simulate_mouse_with_touch(false);
    let mut game = Match::default();
    let mut voices = Voices::load().await;
    let mut started = false;
    let mut displayed_position = 0.;
    let mut goal_flare: Option<(Side, f64)> = None;
    let mut presses = Vec::with_capacity(8);
    loop {
        let (camera, scale, offset) = camera();
        presses.clear();
        for touch in touches() {
            if touch.phase == TouchPhase::Started {
                presses.push((touch.position - offset) / scale);
            }
        }
        if is_mouse_button_pressed(MouseButton::Left) && presses.is_empty() {
            presses.push((Vec2::from(mouse_position()) - offset) / scale);
        }
        if is_key_pressed(KeyCode::M) || presses.iter().any(|p| SOUND.contains(*p)) {
            voices.toggle();
        }
        if !started || game.winner().is_some() {
            if is_key_pressed(KeyCode::Enter) || presses.iter().any(|p| START.contains(*p)) {
                started = true;
                game.reset();
                voices.cancel();
                displayed_position = 0.;
                goal_flare = None;
            }
        } else {
            let board_rect = Rect::new(0., 0., W, H);
            let touch_sides = presses
                .iter()
                .filter(|p| board_rect.contains(**p) && !SOUND.contains(**p))
                .map(|p| if p.x < W / 2. { Side::Red } else { Side::Blue });
            let key_sides = [(KeyCode::A, Side::Red), (KeyCode::L, Side::Blue)]
                .into_iter()
                .filter_map(|(key, side)| is_key_pressed(key).then_some(side));
            for side in touch_sides.chain(key_sides) {
                match game.push(side) {
                    Outcome::Goal(side) | Outcome::Win(side) => {
                        voices.score(game.scores());
                        displayed_position = 0.;
                        goal_flare = Some((side, get_time() + 1.0));
                    }
                    Outcome::Push | Outcome::Finished => {}
                }
            }
        }
        voices.tick();
        displayed_position +=
            (game.position() as f32 - displayed_position) * (1. - (-30. * get_frame_time()).exp());
        clear_background(INK);
        set_camera(&camera);
        board(&game, displayed_position, goal_flare, &voices);
        if !started || game.winner().is_some() {
            overlay(game.winner());
        }
        set_default_camera();
        if screen_width() < screen_height() {
            centered(
                "Rotate for a bigger rink",
                screen_width() / 2.,
                offset.y - 22.,
                23,
                PAPER,
            );
        }
        next_frame().await;
    }
}
