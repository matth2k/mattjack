use macroquad::prelude::*;
use mattjack::graphics::{DrawVec, Text};
use mattjack::{Draw, Redrawable};
use shoo::{
    Bet, Card, Hand, strategy::Decision, strategy::Simulator, strategy::Strategy, table::Outcome,
};

const CONTROLS: &'static str = "Space: Start new hand    A: Hit    S: Stand    D: Double";

// Use from_bytes trick to package font with the binary.
const FONT_BYTES: &[u8] = include_bytes!("../../assets/Code2000-rdLO.ttf");

/// The drawing state of a player in the game
/// It is centered upon the player hand
struct Player {
    /// Current hand we are playing
    hand: Option<Hand>,
    /// The dealers upcard if it's not flipped yet
    upcard: Option<Card>,
    /// The dealer hand once revealed
    dealer: Option<Hand>,
    /// The current decision the player staged
    choice: Option<Decision>,
    /// The current outcome of the hand
    outcome: Option<Outcome>,
    /// The current bankroll of the player
    bankroll: usize,
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MacroQuadGamer")
    }
}

impl Player {
    fn new(bankroll: Bet) -> Self {
        Self {
            hand: None,
            upcard: None,
            dealer: None,
            choice: None,
            outcome: None,
            bankroll: bankroll.units(),
        }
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

        let dealerpos = pos + vec2(6.0, -6.0) * scale;
        if let Some(upcard) = &self.upcard {
            res.push(upcard.render(dealerpos, scale, rotation));
        }

        if let Some(dealer) = &self.dealer {
            res.push(dealer.render(dealerpos, scale, rotation));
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

        res.push(Text::new(
            format!("Bankroll: {}", self.bankroll),
            pos + vec2(0.0, -5.0) * scale,
            rotation,
            font_size,
            font_scale,
            BLACK,
        ));

        res.push(Text::new(
            format!("{}", CONTROLS),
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
        vec![Bet::from(10)]
    }

    fn insure(&self) -> Option<Bet> {
        None
    }

    fn decide(&mut self, hand: &Hand, upcard: Card) -> Option<Decision> {
        let res = self.choice;
        self.upcard = Some(upcard);
        self.hand = Some(hand.clone());
        self.dealer = None;
        self.choice = None;
        self.outcome = None;
        if hand.blackjack() {
            Some(Decision::Stand)
        } else {
            res
        }
    }

    fn process(&mut self, hands: &[Hand], dealer: &Hand, outcomes: &[Outcome]) {
        self.dealer = Some(dealer.clone());
        self.hand = hands.first().cloned();
        self.choice = None;
        self.upcard = None;
        self.outcome = outcomes.first().copied();
    }

    fn shoe_shuffled(&mut self) {}
}

impl Player {
    fn set_decision(&mut self, decision: Decision) {
        self.choice = Some(decision);
    }
}

#[macroquad::main("Matt2k Blackjack")]
async fn main() {
    request_new_screen_size(800.0, 600.0);

    let font =
        load_ttf_font_from_bytes(FONT_BYTES).expect("Failed to load font embedded in binary");
    set_default_font(font);

    let x = screen_width() / 4.0;
    let y = screen_height() * 1.2;
    let rules = shoo::strategy::Rules::pennsylvania(2, 0.7, 0, 1);
    let bankroll = Bet::from(1000);
    let player = Player::new(bankroll.clone());
    let mut sim = Simulator::new(player, bankroll, rules);

    loop {
        clear_background(LIGHTGRAY);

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

        sim.get_strategy(0).render(vec2(x, y), 37.0, 0.0).draw();

        if sim.hand_in_progress() {
            sim.continue_hand();
        } else {
            sim.get_strategy_mut(0).bankroll = sim.get_bankroll(0).units();
        }

        next_frame().await
    }
}
