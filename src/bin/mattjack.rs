use clap::Parser;
use macroquad::audio::load_sound_from_bytes;
use macroquad::miniquad::conf::Icon;
use macroquad::prelude::*;
use mattjack::Player;
use mattjack::shader::{CardShadowShader, FeltShader, SheenShader};
use mattjack::{Draw, Redrawable, ShaderLib, anim::Animate};
use shoo::{Bet, Simulator};
use std::cell::LazyCell;
use std::f32;

// Use from_bytes trick to package font with the binary.
const FONT_BYTES: &[u8] = include_bytes!("../../assets/Code2000-rdLO.ttf");
const SND_BOING: &[u8] = include_bytes!("../../assets/boing2.wav");

/// Matt2k Blackjack
#[derive(Parser, Debug)]
#[command(version, long_about = None)]
struct Args {
    /// The number of decks to use in the shoe
    #[arg(short, long, default_value_t = 2)]
    num_decks: usize,

    /// The max level of hand splitting
    #[arg(short, long, default_value_t = 2)]
    max_split_level: usize,

    /// The number of hands to play at once (1-6)
    #[arg(short, long, default_value_t = 1)]
    amount_hands: usize,

    /// The deck penetration to use in the shoe (0.0-1.0)
    #[arg(short, long, default_value_t = 0.65)]
    penetration: f32,

    /// The initial bankroll to use for the player
    #[arg(short, long, default_value_t = 1000)]
    bankroll: usize,

    /// The bet amount for each hand
    #[arg(short, long, default_value_t = 10)]
    wager: usize,

    /// The resolution scale of the game
    #[arg(short, long, default_value_t = 1.05)]
    scale: f32,

    /// The animation duration for card movements
    #[arg(short, long, default_value_t = 0.45)]
    duration: f32,

    /// The number of times a card is spun
    #[arg(short, long, default_value_t = 2.25)]
    rotations: f32,

    /// Draw the fps count
    #[arg(short, long, default_value_t = false)]
    fps: bool,

    /// Start the game in fullscreen
    #[arg(short = 'x', long, default_value_t = false)]
    fullscreen: bool,

    /// Number of MSAA samples
    #[arg(short = 'j', long, default_value_t = 4)]
    msaa_samples: usize,

    /// Disable fancy graphics shaders
    #[arg(short = 'e', long, default_value_t = false)]
    no_fancy_gfx: bool,

    /// Test perfect basic strategy
    #[arg(short, long, default_value_t = false)]
    test: bool,

    /// Deal the next hand without any user input
    #[arg(short, long, default_value_t = false)]
    continuous: bool,
}

fn get_window_conf(
    msaa_samples: usize,
    scale: f32,
    width: f32,
    height: f32,
    fullscreen: bool,
) -> Conf {
    Conf {
        window_title: "Matt2k Blackjack".to_string(),
        sample_count: msaa_samples as i32,
        window_width: (width * scale) as i32,
        window_height: (height * scale) as i32,
        fullscreen,
        icon: Some(Icon {
            small: include_bytes!("../../assets/icon-16.rgba").to_owned(),
            medium: include_bytes!("../../assets/icon-32.rgba").to_owned(),
            big: include_bytes!("../../assets/icon-64.rgba").to_owned(),
        }),
        ..Default::default()
    }
}

async fn set_font() {
    let font =
        load_ttf_font_from_bytes(FONT_BYTES).expect("Failed to load font embedded in binary");
    set_default_font(font);
    next_frame().await;
}

async fn set_window_size(scale: f32, width: f32, height: f32, wait_time: usize) {
    let screen_width = width * scale;
    let screen_height = height * scale;
    request_new_screen_size(screen_width, screen_height);
    for _ in 0..wait_time {
        clear_background(BLACK);
        next_frame().await;
    }
}

fn main() {
    let args = Args::parse();
    let rules =
        shoo::Rules::pennsylvania(args.num_decks, args.penetration, args.max_split_level, 6);
    let player = Player::new(
        args.bankroll,
        Bet::from(args.wager),
        args.amount_hands.min(rules.max_no_hands),
        rules.clone(),
        args.duration,
        args.rotations,
        args.test,
    );
    let (width, height) = player.get_canvas_size();
    let mut sim = Simulator::new(player, Bet::from(args.bankroll), rules);
    let conf = get_window_conf(
        args.msaa_samples,
        args.scale,
        width,
        height,
        args.fullscreen,
    );

    macroquad::Window::from_config(conf, async move {
        let sound = load_sound_from_bytes(SND_BOING)
            .await
            .expect("Failed to load sound from bytes");
        sim.get_strategy_mut(0).set_sound(sound);
        set_font().await;
        set_window_size(args.scale, width, height, 2).await;
        let mut light_angle = -0.23;

        let shadow = LazyCell::new(|| {
            CardShadowShader::new(
                BLACK.with_alpha(0.5),
                8.0 * args.scale,
                12.0 * args.scale,
                0.23,
                vec2(width, height),
            )
        });
        let felt = LazyCell::new(FeltShader::default);
        let cushion = LazyCell::new(|| SheenShader::new(0.23));
        let mut lib = ShaderLib::new();
        let nolib = ShaderLib::new();
        if !args.no_fancy_gfx {
            lib.insert("poker_drop_shadow".to_string(), &*shadow);
            lib.insert("felt".to_string(), &*felt);
            lib.insert("cushion".to_string(), &*cushion);
        }

        loop {
            light_angle += if cfg!(feature = "debug") {
                0.2 * get_frame_time()
            } else {
                0.01 * get_frame_time()
            };

            let (width, height) = (screen_width(), screen_height());
            let x = width / 2.0;
            let y = height / 2.0;

            if !args.no_fancy_gfx {
                shadow.set_light_pos(light_angle);
                shadow.set_screen_res(vec2(width, height));
                cushion.set_light_pos(light_angle);
            }

            if (is_key_pressed(KeyCode::Space)
                || (args.continuous
                    && sim.get_strategy(0).time_since_decision() >= Player::MIN_WAIT_TIME * 6.0))
                && !sim.hand_in_progress()
                && sim.get_strategy(0).finished_anim()
            {
                sim.get_strategy_mut(0).reset();
                sim.deal_hand();
            }

            let bankroll = sim.get_bankroll(0).units();
            let player = sim.get_strategy_mut(0);

            let rotation = if cfg!(feature = "debug") {
                0.1 * player.time_since_decision()
            } else {
                0.0
            };

            let slib = if is_key_down(KeyCode::Z) {
                &nolib
            } else {
                &lib
            };

            player.capture_user_input();
            player.update_bankroll(bankroll);
            player.step_anim(get_frame_time());
            player
                .render(
                    vec2(x, y),
                    args.scale
                        * (width / player.get_canvas_size().0)
                            .min(height / player.get_canvas_size().1),
                    rotation,
                    slib,
                )
                .draw();

            if args.fps {
                draw_fps();
            }

            if player.finished_anim() && sim.hand_in_progress() {
                sim.continue_hand();
            }

            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Q) {
                break;
            }

            next_frame().await
        }
    });
}
