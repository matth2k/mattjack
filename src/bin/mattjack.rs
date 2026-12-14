use clap::Parser;
use macroquad::prelude::*;
use mattjack::anim::{Animate, Rumble};
use mattjack::graphics::{Anchor, DrawVec, Text, Triangle};
use mattjack::{AnimatedHand, Draw, Redrawable};
use shoo::{
    Bet, Card, Hand, strategy::Decision, strategy::Simulator, strategy::Strategy, table::Outcome,
};
use std::f32;

const BG_COLOR: Color = Color::from_rgba(53, 101, 77, 255);
const GOLD_COLOR: Color = Color::from_rgba(212, 175, 55, 255);
const CONTROLS: &str = "Space: Start new hand    A: Hit    S: Stand    D: Double    F: Split";

// Use from_bytes trick to package font with the binary.
const FONT_BYTES: &[u8] = include_bytes!("../../assets/Code2000-rdLO.ttf");
const MAX_SPLIT_LEVEL: usize = 3;

/// Matt2k Blackjack
#[derive(Parser, Debug)]
#[command(version, long_about = None)]
struct Args {
    /// The number of decks to use in the shoe
    #[arg(short, long, default_value_t = 2)]
    num_decks: usize,

    /// The number of hands to play at once (1-4)
    #[arg(short, long, default_value_t = 1)]
    amount_hands: usize,

    /// The deck penetration to use in the shoe (0.0-1.0)
    #[arg(short, long, default_value_t = 0.7)]
    penetration: f32,

    /// The initial bankroll to use for the player
    #[arg(short, long, default_value_t = 1000)]
    bankroll: usize,

    /// The bet amount for each hand
    #[arg(short, long, default_value_t = 10)]
    wager: usize,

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
    /// Current hands we are playing
    hands: Vec<AnimatedHand>,
    /// The current hand we dealing/playing
    current_hand: usize,
    /// Hand state is up to date
    hand_updated: bool,
    /// This is the first decision
    first_decision: bool,
    /// The dealer hand
    dealer: Option<AnimatedHand>,
    /// A special card to be rumbled
    rumble: Option<Rumble<Card>>,
    /// The current decision the player staged
    choice: Option<Decision>,
    /// The current outcome of the hand
    outcomes: Vec<Outcome>,
    /// The current bankroll of the player
    bankroll: usize,
    /// The current bet amount for the player
    wager: Vec<Bet>,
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
    fn new(bankroll: Bet, amount: Bet, hands: usize, anim_duration: f32, num_spins: usize) -> Self {
        Self {
            hands: Vec::new(),
            current_hand: 0,
            hand_updated: false,
            first_decision: true,
            dealer: None,
            rumble: None,
            choice: None,
            outcomes: Vec::new(),
            bankroll: bankroll.units(),
            wager: vec![amount; hands],
            shuffled: false,
            anim_duration,
            num_spins,
        }
    }

    fn update_hand(&mut self, hand: &Hand) {
        if self.current_hand == self.hands.len() {
            let mut chand = AnimatedHand::default();
            for card in hand.into_iter() {
                chand.insert(card, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
            }
            self.hands.push(chand);
            return;
        }

        if self.current_hand > self.hands.len() {
            panic!(
                "Hand index {} is out of bounds for hands vector of length {}",
                self.current_hand,
                self.hands.len()
            );
        }

        let chand: &mut AnimatedHand = &mut self.hands[self.current_hand];
        for card in hand.into_iter().skip(chand.len()) {
            chand.insert(card, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
        }
    }
}

impl Animate for Player {
    fn step(&mut self, dt: f32) {
        for hand in self.hands.iter_mut() {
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
        let hand_fin = self.hands.iter().all(|hand| hand.finished());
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
        res.push(Anchor::new(pos.x, pos.y));

        let extra_hands = if self.wager.len() > 2 {
            (self.wager.len() - 2) as f32
        } else {
            0.0
        };
        let unit = 5.0 * scale;
        let hand_pos = pos + vec2(-(1.25 + 0.5 * extra_hands) * unit, unit);
        let hand_offset = vec2(1.5 * unit, 0.0);
        let dealer_pos = pos + vec2(0.0, -0.5 * unit);
        let newline_offset = vec2(0.0, 0.25 * unit);

        // All the text positions
        let val_pos = hand_pos + vec2(0.75 * unit, 0.25 * unit);
        let tick_pos = hand_pos + vec2(0.0, -0.75 * unit);
        let help_pos = val_pos + vec2((0.6 - 0.15 * extra_hands) * unit, 0.25 * unit);
        let bankroll_pos = pos + vec2(-1.25 * unit, -1.25 * unit);
        let shuffled_pos = pos + vec2(1.5 * unit, -1.25 * unit);
        let outcome_pos = shuffled_pos + newline_offset;

        let font_size = 30;
        let font_scale = 0.02 * scale;
        for (i, hand) in self.hands.iter().enumerate() {
            res.push(hand.render(hand_pos + i as f32 * hand_offset, scale, rotation));
            let val_txt = match hand.value() {
                Some(val) => format!("{}", val),
                None => "Busted!".to_string(),
            };
            let text = Text::new(
                val_txt,
                val_pos + i as f32 * hand_offset,
                rotation,
                font_size,
                font_scale,
                GOLD_COLOR,
            );
            res.push(text);

            if i == self.current_hand && self.outcomes.is_empty() {
                res.push(Triangle::new(
                    tick_pos + i as f32 * hand_offset,
                    15.0,
                    0.0,
                    GOLD_COLOR,
                ));
            }
        }

        if let Some(dealer) = &self.rumble {
            res.push(dealer.render(dealer_pos, scale, rotation));
        } else if let Some(dealer) = &self.dealer {
            res.push(dealer.render(dealer_pos, scale, rotation));
        }

        for (i, outcome) in self.outcomes.iter().enumerate() {
            let color = match &outcome {
                Outcome::Win => GREEN,
                Outcome::Lose => RED,
                Outcome::Push => YELLOW,
                Outcome::Blackjack => PURPLE,
                _ => BLACK,
            };

            let text = match &outcome {
                Outcome::Win => "Hand won".to_string(),
                Outcome::Lose | Outcome::Forfeit => "Loss".to_string(),
                Outcome::Push => "Push".to_string(),
                Outcome::Blackjack => "Blackjack!".to_string(),
            };

            let text = Text::new(
                text,
                outcome_pos + i as f32 * newline_offset,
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
                shuffled_pos,
                rotation,
                font_size,
                font_scale,
                BLUE,
            );
            res.push(text);
        }

        res.push(Text::new(
            format!("Bankroll: {}", self.bankroll),
            bankroll_pos,
            rotation,
            font_size,
            font_scale,
            GOLD_COLOR,
        ));

        res.push(Text::new(
            CONTROLS.to_string(),
            help_pos,
            rotation,
            font_size,
            font_scale,
            GOLD_COLOR,
        ));

        Box::new(res)
    }
}

impl Strategy for Player {
    fn bet(&self) -> Vec<Bet> {
        self.wager.clone()
    }

    fn insure(&self) -> Option<Bet> {
        None
    }

    fn dealt_hand(&mut self, hand: &Hand, upcard: Card) {
        if self.current_hand == 0 {
            self.hands.clear();
        }

        let mut phand = AnimatedHand::default();
        for c in hand.into_iter() {
            phand.insert(c, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
        }
        self.hands.push(phand);

        let mut dhand = AnimatedHand::default();
        dhand.insert(upcard, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
        self.dealer = Some(dhand);

        if upcard.is_ace() {
            self.rumble = Some(Rumble::new(
                -0.1, 0.1, 0.05, 0.02, 200.0, 300.0, 500.0, 700.0, 2.0, upcard,
            ));
        }

        self.choice = None;
        self.outcomes.clear();
        self.current_hand += 1;
        self.hand_updated = true;
        self.first_decision = true;
    }

    fn decide(&mut self, hand: &Hand, _upcard: Card) -> Option<Decision> {
        let res = self.choice;

        if self.first_decision {
            self.first_decision = false;
            self.current_hand = 0;
        }

        if !hand.dirty() && !self.hand_updated {
            self.current_hand += 1;
            self.hand_updated = true;
        }

        self.update_hand(hand);

        // We either have to update this hand or the next
        if res.is_some() || hand.blackjack() {
            self.hand_updated = false;
        }

        // Split requires hand clearing
        // This will glitch de-sync if the split is against the rules
        if hand.is_pair()
            && hand.split_level() < MAX_SPLIT_LEVEL
            && res.is_some_and(|d| d == Decision::Split)
        {
            self.hands[self.current_hand] = AnimatedHand::default();
            self.hands
                .insert(self.current_hand + 1, AnimatedHand::default());
        }

        self.choice = None;
        if hand.blackjack() || hand.busted() {
            Some(Decision::Stand)
        } else {
            res
        }
    }

    fn process(&mut self, hands: &[Hand], dealer: &Hand, outcomes: &[Outcome]) {
        for (chand, hand) in self.hands.iter_mut().zip(hands.iter()) {
            let clen = chand.len();
            for card in hand.into_iter().skip(clen) {
                chand.insert(card, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
            }
        }

        let dhand = self.dealer.as_mut().unwrap();
        for card in dealer.into_iter().skip(1) {
            dhand.insert(card, vec2(8.0, -12.0), self.num_spins, self.anim_duration);
        }

        self.choice = None;
        self.rumble = None;
        self.outcomes = outcomes.to_vec();
        self.shuffled = false;
        self.current_hand = 0;
        self.hand_updated = true;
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
    let rules =
        shoo::strategy::Rules::pennsylvania(args.num_decks, args.penetration, MAX_SPLIT_LEVEL, 4);
    let bankroll = Bet::from(args.bankroll);
    let player = Player::new(
        bankroll.clone(),
        Bet::from(args.wager),
        args.amount_hands,
        args.duration,
        args.rotations,
    );
    let mut sim = Simulator::new(player, bankroll, rules);

    let conf = Conf {
        window_title: "Matt2k Blackjack".to_string(),
        sample_count: 4,
        ..Default::default()
    };

    let extra_space = if args.amount_hands <= 2 {
        0.0
    } else {
        200.0 * (args.amount_hands - 2) as f32
    };
    macroquad::Window::from_config(conf, async move {
        request_new_screen_size(args.scale * (800.0 + extra_space), args.scale * 600.0);

        let font =
            load_ttf_font_from_bytes(FONT_BYTES).expect("Failed to load font embedded in binary");
        set_default_font(font);

        next_frame().await;
        clear_background(BG_COLOR);
        next_frame().await;

        let x = screen_width() / 2.0;
        let y = screen_height() / 2.0;

        loop {
            clear_background(BG_COLOR);

            if args.fps {
                draw_fps();
            }

            if is_key_pressed(KeyCode::Space) && !sim.hand_in_progress() {
                sim.get_strategy_mut(0).outcomes.clear();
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
            if is_key_pressed(KeyCode::F) {
                sim.get_strategy_mut(0).set_decision(Decision::Split);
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
