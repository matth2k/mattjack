/*!

  Tracks all the game and UI state.

*/

use crate::anim::{Animate, Rumble};
use crate::graphics::{Background, Layer, Text, Triangle};
use crate::suit_quad;
use crate::{AnimatedHand, Draw, Redrawable, ShaderLib};
use macroquad::prelude::*;
use shoo::PABasicStrategy;
use shoo::{Bet, Card, Decision, Hand, Rules, Strategy, table::Outcome};

/// The drawing state of a player in the game
/// It is centered upon the player hand
pub struct Player {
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
    card_num_spins: f32,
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
    /// Animate the hands after initial hands have been dealth
    fn step_hands_anim(&mut self, dt: f32) {
        let mut rdy = true;
        for hand in self.hands.iter_mut() {
            if rdy || hand.finished_anim() {
                hand.step_anim(dt);
            }
            rdy &= hand.finished_anim();
        }
    }

    /// Animate the initial two cards for each hand, staggered
    fn step_initial_hands_anim(&mut self, dt: f32) {
        let mut num_dealt = self.hands.last().map_or(0, |h| h.num_dealt_cards());

        if let Some(first) = self.hands.first_mut() {
            if first.num_dealt_cards() <= num_dealt || first.finished_anim() {
                first.step_anim(dt);
            }
            num_dealt = first.num_dealt_cards();
        }

        for hand in self.hands.iter_mut().skip(1) {
            if hand.num_dealt_cards() < num_dealt || hand.finished_anim() {
                hand.step_anim(dt);
            }
            num_dealt = hand.num_dealt_cards();
        }
    }
}

impl Animate for Player {
    fn step_anim(&mut self, dt: f32) {
        if self.first_decision {
            self.step_initial_hands_anim(dt);
        } else {
            self.step_hands_anim(dt);
        }

        if let Some(dealer) = &mut self.dealer {
            dealer.step_anim(dt);
        }
        if let Some(rumble) = &mut self.rumble {
            rumble.step_anim(dt);
        }
        self.time_since_decision += dt;
    }

    fn finished_anim(&self) -> bool {
        let hand_fin = self.hands.iter().all(|hand| hand.finished_anim());
        let dealer_fin = match &self.dealer {
            Some(dealer) => dealer.finished_anim(),
            None => true,
        };
        hand_fin && dealer_fin
    }
}

impl Player {
    const BG_COLOR: Color = Color::from_rgba(53, 101, 77, 255);
    const LITE_COLOR: Color = Color::from_rgba(70, 128, 90, 255);
    const GOLD_COLOR: Color = Color::from_rgba(212, 175, 55, 255);
    const RED_COLOR: Color = Color::from_rgba(120, 32, 42, 255);

    const CONTROLS: &str = "Space: Start new hand    A: Hit    S: Stand    D: Double    F: Split";

    const CARD_SCALE: f32 = 39.0;
    const FONT_SCALE: f32 = 0.9;

    fn outcome_color_txt(outcome: Outcome) -> (Color, String) {
        match outcome {
            Outcome::Win => (GREEN, "Hand won".to_string()),
            Outcome::Lose | Outcome::Forfeit => (RED, "Loss".to_string()),
            Outcome::Push => (YELLOW, "Push".to_string()),
            Outcome::Blackjack => (PURPLE, "Blackjack!".to_string()),
        }
    }

    fn make_quad() -> impl for<'a, 'b> Redrawable<'a, 'b> {
        suit_quad(256, Self::LITE_COLOR).repeat().repeat()
    }

    fn render_table_layer<'a>(
        &self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'a>,
    ) -> Layer<'a> {
        let mut res = Layer::new();

        res.push(Background::new(pos.x, pos.y, Self::BG_COLOR));

        if let Some(felt) = lib.get("felt") {
            let mut table_felt = felt.render(
                pos,
                scale * self.table_height.max(self.table_width) * 1.42,
                rotation,
                lib,
            );
            table_felt.color(Self::BG_COLOR);
            res.push(table_felt)
        }

        res.push(Self::make_quad().render(pos, scale, -0.22, lib));
        res.push(Text::new(
            "MATTJACK".to_string(),
            pos + vec2(0.0, 0.0),
            rotation,
            48,
            Self::FONT_SCALE * scale,
            Self::GOLD_COLOR,
        ));
        res.push(Text::new(
            "PAYS 3 TO 2".to_string(),
            pos + vec2(0.0, 48.0 * Self::FONT_SCALE * scale),
            rotation,
            32,
            Self::FONT_SCALE * scale,
            Self::RED_COLOR,
        ));

        if let Some(felt) = lib.get("felt") {
            for d in res.iter_mut_boxed().skip(2) {
                *d = felt.texturize(std::mem::take(d));
            }
        }

        res
    }

    fn render_hand_layer<'a>(
        &self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'a>,
    ) -> Layer<'a> {
        let mut res = Layer::new();

        let num_hands = (self.hands.len() + 1) as f32;
        let hand_sep = (scale * self.table_width) / num_hands;
        let hand_offset = vec2(hand_sep, 0.0);
        let hand_pos = pos
            + vec2(0.0, 0.31 * self.table_height * scale)
            + ((num_hands / 2.0) - 1.0) * hand_offset;

        // Scale for card and card font elements
        let unit = 2.5 * Self::CARD_SCALE * scale;
        let font_size = 30;

        // Associate hand elements
        let val_pos = hand_pos + vec2(1.15 * unit, 0.5 * unit);
        let tick_pos = hand_pos + vec2(0.0, -1.5 * unit);

        for (i, hand) in self.hands.iter().enumerate() {
            let cpos = hand_pos - i as f32 * hand_offset;
            let arc_height = vec2(
                0.0,
                -0.0005 * (cpos.x - pos.x) * (cpos.x - pos.x) / (scale * scale),
            );
            res.push(hand.render(cpos + arc_height, Self::CARD_SCALE * scale, rotation, lib));
            let val_txt = match hand.value() {
                Some(val) => format!("{}", val),
                None => "Busted!".to_string(),
            };

            if let Some(&outcome) = self.outcomes.get(i)
                && self.finished_anim()
            {
                let (color, text) = Self::outcome_color_txt(outcome);
                let text = Text::new(
                    text,
                    val_pos - i as f32 * hand_offset + arc_height,
                    rotation,
                    font_size,
                    Self::FONT_SCALE * scale * 0.8,
                    color,
                );
                res.push(text);
            } else if hand.finished_anim() {
                let text = Text::new(
                    val_txt,
                    val_pos - i as f32 * hand_offset + arc_height,
                    rotation,
                    font_size,
                    Self::FONT_SCALE * scale * 0.8,
                    Self::GOLD_COLOR,
                );
                res.push(text);
            }

            if i == self.current_hand && self.outcomes.is_empty() {
                res.push(Triangle::new(
                    tick_pos - i as f32 * hand_offset + arc_height,
                    0.5 * Self::CARD_SCALE * scale,
                    0.0,
                    Self::GOLD_COLOR,
                ));
            }
        }

        res
    }

    fn render_dealer_layer<'a>(
        &self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'a>,
    ) -> Layer<'a> {
        let mut res = Layer::new();

        let dealer_pos = pos + vec2(0.0, -0.17 * self.table_height * scale);
        if let Some(dealer) = &self.rumble {
            res.push(dealer.render(dealer_pos, Self::CARD_SCALE * scale, rotation, lib));
        } else if let Some(dealer) = &self.dealer {
            res.push(dealer.render(dealer_pos, Self::CARD_SCALE * scale, rotation, lib));
        }

        res
    }

    fn render_ui_layer<'a>(
        &self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'a>,
    ) -> Layer<'a> {
        let mut res = Layer::new();

        let dealer_pos = pos + vec2(0.0, -0.17 * self.table_height * scale);
        let help_pos = pos + vec2(0.0, 0.45 * self.table_height * scale);
        let bankroll_pos = pos
            + vec2(
                -0.37 * self.table_height * scale,
                -0.4 * self.table_height * scale,
            );
        let shuffled_pos = dealer_pos
            + vec2(
                0.35 * self.table_height * scale,
                -0.15 * self.table_height * scale,
            );

        // Card text positions
        let font_size = 30;

        if self.shuffled {
            let text = Text::new(
                "Shoe shuffled!".to_string(),
                shuffled_pos,
                rotation,
                font_size,
                Self::FONT_SCALE * scale,
                BLUE,
            );
            res.push(text);
        }

        res.push(Text::new(
            format!("Bankroll: {}", self.bankroll),
            bankroll_pos,
            rotation,
            font_size,
            Self::FONT_SCALE * scale * 0.95,
            Self::GOLD_COLOR,
        ));

        res.push(Text::new(
            Self::CONTROLS.to_string(),
            help_pos,
            rotation,
            font_size,
            Self::FONT_SCALE * scale * 0.72,
            Self::GOLD_COLOR,
        ));

        if let Some(felt) = lib.get("felt") {
            for d in res.iter_mut_boxed() {
                *d = felt.texturize(std::mem::take(d));
            }
        }

        res
    }
}

impl<'a, 'b> Redrawable<'a, 'b> for Player {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        let mut res = Layer::new();

        res.push(self.render_table_layer(pos, scale, 0.0, lib));
        res.push(self.render_dealer_layer(pos, scale, 0.0, lib));
        res.push(self.render_hand_layer(pos, scale, 0.0, lib));
        res.push(self.render_ui_layer(pos, scale, 0.0, lib));
        res.rotate_about_center(rotation);
        Box::new(res)
    }
}

impl Player {
    const DEAL_DISTANCE: Vec2 = vec2(10.0, -20.0);

    const RUMBLE_MAGNITUDE: f32 = 0.1;
    const RUMBLE_FREQ: f32 = 200.0;
    const RUMBLE_DURATION: f32 = 2.0;

    /// Update the redrawable state of dealer hand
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

    /// Update the redrawable state of dealer hand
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

    /// Update redrawable state of the current player hand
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

        let res = if self.finished_anim()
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
    /// Minimum time to wait before consuming bot/computer decisions
    pub const MIN_WAIT_TIME: f32 = 0.3;

    /// Create a new Blackjack player with the given parameters
    pub fn new(
        bankroll: usize,
        bet_per_hand: Bet,
        num_hands: usize,
        rules: Rules,
        card_anim_duration: f32,
        card_num_spins: f32,
        use_bot: bool,
    ) -> Self {
        let bot: Option<Box<dyn Strategy>> = if use_bot {
            Some(Box::new(PABasicStrategy::new(Vec::new())))
        } else {
            None
        };

        Self {
            rules,
            bankroll,
            wager: vec![bet_per_hand; num_hands],
            bot,
            card_anim_duration,
            card_num_spins,
            table_width: (num_hands + 2) as f32 * 200.0 + 50.0,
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

    /// Get the player canvas size
    pub fn get_canvas_size(&self) -> (f32, f32) {
        (self.table_width, self.table_height)
    }

    /// Set the player's next decision
    fn set_decision(&mut self, decision: Decision) {
        self.choice = Some(decision);
    }

    /// Reset the player for the next hand
    pub fn reset(&mut self) {
        self.outcomes.clear();
        self.choice = None;
    }

    /// Returns the time since the last decision
    pub fn time_since_decision(&self) -> f32 {
        self.time_since_decision
    }

    /// Update the bankroll state
    pub fn update_bankroll(&mut self, bankroll: usize) {
        self.bankroll = bankroll;
    }

    /// Capture user input for the next decision
    pub fn capture_user_input(&mut self) {
        if is_key_pressed(KeyCode::A) {
            self.set_decision(Decision::Hit);
        }
        if is_key_pressed(KeyCode::S) {
            self.set_decision(Decision::Stand);
        }
        if is_key_pressed(KeyCode::D) {
            self.set_decision(Decision::Double);
        }
        if is_key_pressed(KeyCode::F) {
            self.set_decision(Decision::Split);
        }
    }
}
