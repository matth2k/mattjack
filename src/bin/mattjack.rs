use clap::Parser;
use macroquad::prelude::*;
use mattjack::anim::{Animate, Rumble};
use mattjack::graphics::{DrawVec, Text};
use mattjack::{AnimatedHand, Draw, Redrawable};
use shoo::{
    Bet, Card, Hand, strategy::Decision, strategy::Simulator, strategy::Strategy, table::Outcome,
};
use std::f32;

const CONTROLS: &str = "Space: Start new hand    A: Hit    S: Stand    D: Double";

// Use from_bytes trick to package font with the binary.
const FONT_BYTES: &[u8] = include_bytes!("../../assets/Code2000-rdLO.ttf");

/// Matt2k Blackjack
#[derive(Parser, Debug)]
#[command(version, long_about = None)]
struct Args {
    /// The number of decks to use in the shoe
    #[arg(short, long, default_value_t = 2)]
    num_decks: usize,

    /// The deck penetration to use in the shoe (0.0-1.0)
    #[arg(short, long, default_value_t = 0.7)]
    penetration: f32,

    /// The initial bankroll to use for the player
    #[arg(short, long, default_value_t = 1000)]
    bankroll: usize,

    /// The bet amount for each hand
    #[arg(short, long, default_value_t = 10)]
    amount: usize,

    /// The resolution scale of the game
    #[arg(short, long, default_value_t = 1.0)]
    scale: f32,

    /// The animation duration for card movements
    #[arg(short, long, default_value_t = 0.45)]
    duration: f32,

    /// The number of times a card is spun
    #[arg(short, long, default_value_t = 2)]
    rotations: usize,

    /// Draw the fps count
    #[arg(short, long, default_value_t = false)]
    fps: bool,
}

/// The drawing state of a player in the game
/// It is centered upon the player hand
struct Player {
    /// Current hand we are playing
    hand: Option<AnimatedHand>,
    /// The dealer hand
    dealer: Option<AnimatedHand>,
    /// A special card to be rumbled
    rumble: Option<Rumble<Card>>,
    /// The current decision the player staged
    choice: Option<Decision>,
    /// The current outcome of the hand
    outcome: Option<Outcome>,
    /// The current bankroll of the player
    bankroll: usize,
    /// The current bet amount for the player
    amount: Bet,
    /// The deck was just shuffled
    shuffled: bool,
    /// Animation time duration,
    anim_duration: f32,
    /// Number of spins for the animation
    num_spins: usize,
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MacroQuadGamer")
    }
}

impl Player {
    fn new(bankroll: Bet, amount: Bet, anim_duration: f32, num_spins: usize) -> Self {
        Self {
            hand: None,
            dealer: None,
            rumble: None,
            choice: None,
            outcome: None,
            bankroll: bankroll.units(),
            amount,
            shuffled: false,
            anim_duration,
            num_spins,
        }
    }

    /// Returns true if the hand is new relative to the player state
    fn new_hand_relative(&self, hand: &Hand) -> bool {
        match &self.hand {
            Some(phand) => hand.len() == 2 && **phand != *hand,
            None => true,
        }
    }

    /// Returns `true` if the hand was replaced
    fn update_hand(&mut self, hand: &Hand) -> bool {
        let new_hand = self.new_hand_relative(hand);
        if new_hand {
            let mut phand = AnimatedHand::default();
            for c in hand.into_iter() {
                phand.insert(c, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
            }
            self.hand = Some(phand);
        } else if self.hand.as_ref().unwrap().len() < hand.len() {
            self.hand.as_mut().unwrap().insert(
                hand.last().unwrap(),
                vec2(8.0, -12.0),
                self.num_spins,
                self.anim_duration,
            );
        }
        new_hand
    }
}

impl Animate for Player {
    fn step(&mut self, dt: f32) {
        if let Some(hand) = &mut self.hand {
            hand.step(dt);
        }
        if let Some(dealer) = &mut self.dealer {
            dealer.step(dt);
        }
        if let Some(rumble) = &mut self.rumble {
            rumble.step(dt);
        }
    }

    fn finished(&self) -> bool {
        let hand_fin = match &self.hand {
            Some(hand) => hand.finished(),
            None => true,
        };
        let dealer_fin = match &self.dealer {
            Some(dealer) => dealer.finished(),
            None => true,
        };
        hand_fin && dealer_fin
    }
}

impl Redrawable for Player {
    fn render(&self, pos: Vec2, scale: f32, rotation: f32) -> Box<dyn Draw> {
        let mut res = DrawVec::new();
        let font_size = 30;
        let font_scale = 0.02 * scale;
        if let Some(hand) = &self.hand {
            res.push(hand.render(pos, scale, rotation));
            if let Some(val) = hand.value() {
                let text = Text::new(
                    format!("Value: {}", val),
                    pos + vec2(8.0, -1.0) * scale,
                    rotation,
                    font_size,
                    font_scale,
                    BLACK,
                );
                res.push(text);
            }
        }

        if let Some(dealer) = &self.rumble {
            res.push(dealer.render(pos + vec2(6.0, -6.0) * scale, scale, rotation));
        } else if let Some(dealer) = &self.dealer {
            res.push(dealer.render(pos + vec2(6.0, -6.0) * scale, scale, rotation));
        }

        if let Some(outcome) = &self.outcome {
            let color = match &outcome {
                Outcome::Win => GREEN,
                Outcome::Lose => RED,
                Outcome::Push => YELLOW,
                Outcome::Blackjack => PURPLE,
                _ => BLACK,
            };

            let text = Text::new(
                format!("Outcome: {:?}", outcome),
                pos + vec2(12.0, -5.0) * scale,
                rotation,
                font_size,
                font_scale,
                color,
            );
            res.push(text);
        }

        if self.shuffled {
            let text = Text::new(
                "Shoe shuffled!".to_string(),
                pos + vec2(12.0, -8.0) * scale,
                rotation,
                font_size,
                font_scale,
                BLUE,
            );
            res.push(text);
        }

        res.push(Text::new(
            format!("Bankroll: {}", self.bankroll),
            pos + vec2(0.0, -5.0) * scale,
            rotation,
            font_size,
            font_scale,
            BLACK,
        ));

        res.push(Text::new(
            CONTROLS.to_string(),
            pos + vec2(7.0, 2.5) * scale,
            rotation,
            font_size,
            font_scale,
            BLACK,
        ));

        Box::new(res)
    }
}

impl Strategy for Player {
    fn bet(&self) -> Vec<Bet> {
        vec![self.amount.clone()]
    }

    fn insure(&self) -> Option<Bet> {
        None
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        let res = self.choice;

        if self.update_hand(hand) {
            if upcard.is_ace() {
                self.rumble = Some(Rumble::new(
                    0.1, 0.1, 0.05, 0.02, 200.0, 300.0, 500.0, 700.0, 2.0, upcard,
                ));
            }

            let mut dhand = AnimatedHand::default();
            dhand.insert(upcard, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
            self.dealer = Some(dhand);
        }

        self.choice = None;
        self.outcome = None;

        if hand.blackjack() {
            Some(Decision::Stand)
        } else {
            res
        }
    }

    fn process(&mut self, hands: &[Hand], dealer: &Hand, outcomes: &[Outcome]) {
        let hand = hands.first().unwrap();
        if self.update_hand(hand) {
            let mut dhand = AnimatedHand::default();
            for card in dealer.into_iter() {
                dhand.insert(card, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
            }
            self.dealer = Some(dhand);
        } else {
            for card in dealer.into_iter().skip(1) {
                self.dealer.as_mut().unwrap().insert(
                    card,
                    vec2(8.0, -12.0),
                    self.num_spins,
                    self.anim_duration,
                );
            }
        }

        self.choice = None;
        self.rumble = None;
        self.outcome = outcomes.first().copied();
        self.shuffled = false;
    }

    fn shoe_shuffled(&mut self) {
        self.shuffled = true;
    }
}

impl Player {
    fn set_decision(&mut self, decision: Decision) {
        self.choice = Some(decision);
    }
}

fn main() {
    let args = Args::parse();
    let rules = shoo::strategy::Rules::pennsylvania(args.num_decks, args.penetration, 0, 1);
    let bankroll = Bet::from(args.bankroll);
    let player = Player::new(
        bankroll.clone(),
        Bet::from(args.amount),
        args.duration,
        args.rotations,
    );
    let mut sim = Simulator::new(player, bankroll, rules);

    let conf = Conf {
        window_title: "Matt2k Blackjack".to_string(),
        sample_count: 4,
        ..Default::default()
    };

    macroquad::Window::from_config(conf, async move {
        request_new_screen_size(args.scale * 800.0, args.scale * 600.0);

        let font =
            load_ttf_font_from_bytes(FONT_BYTES).expect("Failed to load font embedded in binary");
        set_default_font(font);

        let x = screen_width() / 4.0;
        let y = screen_height() * 1.2 * args.scale;

        loop {
            clear_background(LIGHTGRAY);

            if args.fps {
                draw_fps();
            }

            if is_key_pressed(KeyCode::Space) && !sim.hand_in_progress() {
                sim.get_strategy_mut(0).outcome = None;
                sim.get_strategy_mut(0).choice = None;
                sim.deal_hand();
            }

            if is_key_pressed(KeyCode::A) {
                sim.get_strategy_mut(0).set_decision(Decision::Hit);
            }
            if is_key_pressed(KeyCode::S) {
                sim.get_strategy_mut(0).set_decision(Decision::Stand);
            }
            if is_key_pressed(KeyCode::D) {
                sim.get_strategy_mut(0).set_decision(Decision::Double);
            }

            sim.get_strategy_mut(0).step(get_frame_time());
            sim.get_strategy(0)
                .render(vec2(x, y), args.scale * 37.0, 0.0)
                .draw();

            if sim.hand_in_progress() && sim.get_strategy(0).finished() {
                sim.continue_hand();
            } else {
                sim.get_strategy_mut(0).bankroll = sim.get_bankroll(0).units();
            }

            next_frame().await
        }
    });
}
