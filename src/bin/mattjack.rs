use clap::Parser;
use macroquad::prelude::*;
use mattjack::anim::{Animate, Rumble};
use mattjack::graphics::{Anchor, DrawVec, Text, Triangle};
use mattjack::{AnimatedHand, Draw, Redrawable};
use shoo::strategy::{Decision, PABasicStrategy, Rules, Simulator, Strategy};
use shoo::{Bet, Card, Hand, table::Outcome};
use std::f32;

const BG_COLOR: Color = Color::from_rgba(53, 101, 77, 255);
const GOLD_COLOR: Color = Color::from_rgba(212, 175, 55, 255);
const CONTROLS: &str = "Space: Start new hand    A: Hit    S: Stand    D: Double    F: Split";

// Use from_bytes trick to package font with the binary.
const FONT_BYTES: &[u8] = include_bytes!("../../assets/Code2000-rdLO.ttf");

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

    /// Number of MSAA samples
    #[arg(short = 'j', long, default_value_t = 4)]
    msaa_samples: usize,

    /// Test perfect basic strategy
    #[arg(short, long, default_value_t = false)]
    test: bool,

    /// Deal the next hand without any user input
    #[arg(short, long, default_value_t = false)]
    continuous: bool,
}

/// The drawing state of a player in the game
/// It is centered upon the player hand
struct Player {
    /// All the game parameters
    /// The rules the player has to follow
    rules: Rules,
    /// The current bankroll of the player
    bankroll: usize,
    /// The current bet amount for the player
    wager: Vec<Bet>,
    /// Use a bot to play the game instead of manual input
    bot: Option<Box<dyn Strategy>>,
    /// Animation/gui parameters
    /// Animation time duration,
    card_anim_duration: f32,
    /// Number of spins for the animation
    card_num_spins: usize,
    /// Width of the table (relative to  base scale)
    table_width: f32,
    /// Height of the table (relative to base scale)
    table_height: f32,
    /// Drawable components
    /// Current hands we are playing
    hands: Vec<AnimatedHand>,
    /// The dealer hand
    dealer: Option<AnimatedHand>,
    /// A special card to be rumbled
    rumble: Option<Rumble<Card>>,
    /// The current decision the player staged
    choice: Option<Decision>,
    /// The current outcome of the hand
    outcomes: Vec<Outcome>,
    /// Game state tracking
    /// The current hand we are dealing/playing
    current_hand: usize,
    /// This is the first decision
    first_decision: bool,
    /// Last decision was a double
    last_was_double: bool,
    /// The deck was just shuffled
    shuffled: bool,
    /// Time since last decision
    time_since_decision: f32,
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MacroQuadGamer")
    }
}

impl Player {
    const DEAL_DISTANCE: Vec2 = vec2(8.0, -14.0);
    const RUMBLE_MAGNITUDE: f32 = 0.1;
    const RUMBLE_FREQ: f32 = 200.0;
    const RUMBLE_DURATION: f32 = 2.0;
    const MIN_WAIT_TIME: f32 = 0.3;

    fn new(
        bankroll: Bet,
        bet_per_hand: Bet,
        num_hands: usize,
        rules: Rules,
        card_anim_duration: f32,
        card_num_spins: usize,
        use_bot: bool,
    ) -> Self {
        let bot: Option<Box<dyn Strategy>> = if use_bot {
            Some(Box::new(PABasicStrategy::new(Vec::new())))
        } else {
            None
        };

        Self {
            rules,
            bankroll: bankroll.units(),
            wager: vec![bet_per_hand; num_hands],
            bot,
            card_anim_duration,
            card_num_spins,
            table_width: (num_hands + 2) as f32 * 200.0,
            table_height: 600.0,
            hands: Vec::new(),
            dealer: None,
            rumble: None,
            choice: None,
            outcomes: Vec::new(),
            current_hand: 0,
            first_decision: true,
            last_was_double: false,
            shuffled: false,
            time_since_decision: 0.0,
        }
    }

    /// Update the draw state of dealer hand
    fn update_upcard(&mut self, upcard: Card) {
        let mut dhand = AnimatedHand::default();
        dhand.insert(
            upcard,
            Self::DEAL_DISTANCE,
            self.card_num_spins,
            self.card_anim_duration,
        );
        self.dealer = Some(dhand);

        if upcard.is_ace() {
            self.rumble = Some(Rumble::new(
                -Self::RUMBLE_MAGNITUDE,
                Self::RUMBLE_MAGNITUDE,
                Self::RUMBLE_MAGNITUDE / 4.0,
                Self::RUMBLE_MAGNITUDE / 8.0,
                Self::RUMBLE_FREQ,
                Self::RUMBLE_FREQ * 1.5,
                Self::RUMBLE_FREQ * 2.5,
                Self::RUMBLE_FREQ * 3.5,
                Self::RUMBLE_DURATION,
                upcard,
            ));
        }
    }

    /// Update the draw state of dealer hand
    fn update_dealer_hand(&mut self, hand: &Hand) {
        let dhand = self.dealer.get_or_insert_default();
        for card in hand.into_iter().skip(dhand.len()) {
            dhand.insert(
                card,
                Self::DEAL_DISTANCE,
                self.card_num_spins,
                self.card_anim_duration,
            );
        }
        self.rumble = None;
    }

    /// Update draw state of the current player hand
    fn update_current_hand(&mut self, hand: &Hand) {
        let chand: &mut AnimatedHand = &mut self.hands[self.current_hand];
        for card in hand.into_iter().skip(chand.len()) {
            chand.insert(
                card,
                Self::DEAL_DISTANCE,
                self.card_num_spins,
                self.card_anim_duration,
            );
        }
    }

    /// Returns true if this is the last decision
    fn is_last_decision(&self, hand: &Hand, decision: Option<Decision>) -> bool {
        if hand.blackjack() || hand.busted() || self.rules.must_stand(hand) {
            return true;
        }

        if decision == Some(Decision::Stand) {
            return true;
        }

        decision == Some(Decision::Surrender) && self.rules.can_surrender(hand)
    }

    fn outcome_color_txt(outcome: Outcome) -> (Color, String) {
        match outcome {
            Outcome::Win => (GREEN, "Hand won".to_string()),
            Outcome::Lose | Outcome::Forfeit => (RED, "Loss".to_string()),
            Outcome::Push => (YELLOW, "Push".to_string()),
            Outcome::Blackjack => (PURPLE, "Blackjack!".to_string()),
        }
    }
}

impl Animate for Player {
    fn step(&mut self, dt: f32) {
        // Each hand should block on the priors
        let mut fin = true;
        for hand in self.hands.iter_mut() {
            if fin || hand.finished() {
                hand.step(dt);
            }
            fin &= hand.finished();
        }
        if let Some(dealer) = &mut self.dealer {
            dealer.step(dt);
        }
        if let Some(rumble) = &mut self.rumble {
            rumble.step(dt);
        }
        self.time_since_decision += dt;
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

        let num_hands = (self.hands.len() + 1) as f32;
        let hand_sep = (scale * self.table_width) / num_hands;
        let hand_offset = vec2(hand_sep, 0.0);

        let hand_pos = pos
            + vec2(0.0, 0.31 * self.table_height * scale)
            + ((num_hands / 2.0) - 1.0) * hand_offset;
        let dealer_pos = pos + vec2(0.0, -0.17 * self.table_height * scale);
        let help_pos = pos + vec2(0.0, 0.45 * self.table_height * scale);
        let bankroll_pos = pos
            + vec2(
                -0.4 * self.table_height * scale,
                -0.4 * self.table_height * scale,
            );
        let shuffled_pos = dealer_pos
            + vec2(
                0.35 * self.table_height * scale,
                -0.15 * self.table_height * scale,
            );

        // Scale relative to cards
        let font_scale = 0.9 * scale;
        let card_scale = 37.0 * scale;
        let unit = 2.5 * card_scale;

        // Card text positions
        let val_pos = hand_pos + vec2(1.15 * unit, 0.5 * unit);
        let tick_pos = hand_pos + vec2(0.0, -1.5 * unit);
        let font_size = 30;

        if let Some(dealer) = &self.rumble {
            res.push(dealer.render(dealer_pos, card_scale, rotation));
        } else if let Some(dealer) = &self.dealer {
            res.push(dealer.render(dealer_pos, card_scale, rotation));
        }

        for (i, hand) in self.hands.iter().enumerate() {
            let cpos = hand_pos - i as f32 * hand_offset;
            let arc_height = vec2(
                0.0,
                -0.0005 * (cpos.x - pos.x) * (cpos.x - pos.x) / (scale * scale),
            );
            res.push(hand.render(cpos + arc_height, card_scale, rotation));
            let val_txt = match hand.value() {
                Some(val) => format!("{}", val),
                None => "Busted!".to_string(),
            };

            if let Some(&outcome) = self.outcomes.get(i) {
                let (color, text) = Self::outcome_color_txt(outcome);
                let text = Text::new(
                    text,
                    val_pos - i as f32 * hand_offset + arc_height,
                    rotation,
                    font_size,
                    font_scale * 0.8,
                    color,
                );
                res.push(text);
            } else if hand.finished() {
                let text = Text::new(
                    val_txt,
                    val_pos - i as f32 * hand_offset + arc_height,
                    rotation,
                    font_size,
                    font_scale * 0.8,
                    GOLD_COLOR,
                );
                res.push(text);
            }

            if i == self.current_hand && self.outcomes.is_empty() {
                res.push(Triangle::new(
                    tick_pos - i as f32 * hand_offset + arc_height,
                    0.5 * card_scale,
                    0.0,
                    GOLD_COLOR,
                ));
            }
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
            font_scale * 0.9,
            GOLD_COLOR,
        ));

        res.push(Text::new(
            CONTROLS.to_string(),
            help_pos,
            rotation,
            font_size,
            font_scale * 0.7,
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
            self.outcomes.clear();
            self.first_decision = true;
        }

        self.hands.push(AnimatedHand::default());
        self.update_current_hand(hand);
        self.current_hand += 1;

        self.update_upcard(upcard);
        self.choice = None;
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        if self.first_decision {
            self.first_decision = false;
            self.current_hand = 0;
        }

        self.update_current_hand(hand);

        let res = if self.finished()
            && self.time_since_decision >= Self::MIN_WAIT_TIME
            && let Some(s) = &mut self.bot
        {
            let d = s.decide(hand, upcard);
            eprintln!("{:?}\t\tUpcard:\t{}\t{}", d.unwrap(), upcard, hand);
            d
        } else {
            self.choice
        };

        // Split requires creating a second animated hand
        if res.is_some_and(|d| d == Decision::Split) && self.rules.can_split(hand) {
            let (h1, h2) = self.hands[self.current_hand].split_anim().unwrap();
            self.hands[self.current_hand] = h1;
            self.hands.insert(self.current_hand + 1, h2);
        }

        if self.is_last_decision(hand, res) || self.last_was_double {
            self.current_hand += 1;
        }

        self.choice = None;
        self.last_was_double =
            res.is_some_and(|d| d == Decision::Double) && self.rules.can_double(hand);

        if res.is_some() {
            self.time_since_decision = 0.0;
        }

        if hand.blackjack() || hand.busted() || self.rules.must_stand(hand) {
            Some(Decision::Stand)
        } else {
            res
        }
    }

    fn process(&mut self, hands: &[Hand], dealer: &Hand, outcomes: &[Outcome]) {
        self.current_hand = 0;
        for hand in hands {
            self.update_current_hand(hand);
            self.current_hand += 1;
        }

        self.update_dealer_hand(dealer);

        self.choice = None;
        self.outcomes = outcomes.to_vec();
        self.shuffled = false;
        self.current_hand = 0;
        self.time_since_decision = 0.0;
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
    let rules = shoo::strategy::Rules::pennsylvania(
        args.num_decks,
        args.penetration,
        args.max_split_level,
        args.amount_hands,
    );
    let bankroll = Bet::from(args.bankroll);
    let player = Player::new(
        bankroll.clone(),
        Bet::from(args.wager),
        args.amount_hands,
        rules.clone(),
        args.duration,
        args.rotations,
        args.test,
    );
    let mut sim = Simulator::new(player, bankroll, rules);

    let conf = Conf {
        window_title: "Matt2k Blackjack".to_string(),
        sample_count: args.msaa_samples as i32,
        ..Default::default()
    };

    let width = (2 + args.amount_hands.max(2)) as f32 * 200.0;
    macroquad::Window::from_config(conf, async move {
        request_new_screen_size(args.scale * width, args.scale * 600.0);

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

            if (is_key_pressed(KeyCode::Space)
                || (args.continuous
                    && sim.get_strategy(0).time_since_decision >= Player::MIN_WAIT_TIME * 6.0))
                && !sim.hand_in_progress()
            {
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
                .render(vec2(x, y), args.scale, 0.0)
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
