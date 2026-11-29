use game::{Draw, DrawVec, Redrawable, Text};
use macroquad::prelude::*;
use shoo::{
    Bet, Card, Hand, strategy::Decision, strategy::Simulator, strategy::Strategy, table::Outcome,
};

struct Player {
    /// Current hand we are playing
    hand: Option<Hand>,
    /// The dealers upcard if it's not flipped yet
    upcard: Option<Card>,
    /// The hand once revealed
    dealer: Option<Hand>,
    /// The current decision the player staged
    choice: Option<Decision>,
    /// The current outcome of the hand
    outcome: Option<Outcome>,
}

impl std::fmt::Display for Player {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "MacroQuadGamer")
    }
}

impl Player {
    fn new() -> Self {
        Self {
            hand: None,
            upcard: None,
            dealer: None,
            choice: None,
            outcome: None,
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

        Box::new(res)
    }
}

impl Strategy for Player {
    fn bet(&self) -> Vec<Bet> {
        vec![Bet::from(5)]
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

    fn stand_blackjack(&mut self) {
        if let Some(hand) = &self.hand
            && hand.blackjack()
        {
            self.choice = Some(Decision::Stand);
        }
    }
}

#[macroquad::main("Game")]
async fn main() {
    request_new_screen_size(800.0, 600.0);
    let packaged = load_ttf_font("assets/Code2000-rdLO.ttf")
        .await
        .expect("Failed to load  packaged font");

    set_default_font(packaged);

    let x = screen_width() / 4.0;
    let y = screen_height() * 1.1;
    let player = Player::new();
    let rules = shoo::strategy::Rules::default();
    let bankroll = Bet::from(1000);
    let mut sim = Simulator::new(player, bankroll, rules);

    loop {
        clear_background(LIGHTGRAY);

        if is_key_pressed(KeyCode::Space) && !sim.hand_in_progress() {
            eprintln!("Starting new hand");
            sim.get_strategy_mut(0).outcome = None;
            sim.get_strategy_mut(0).choice = None;
            sim.start_hand(vec![(0, Bet::from(5))]);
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

        let amt = sim.get_bankroll(0).units();
        Text::new(
            format!("Bankroll: {}", amt),
            vec2(100.0, 100.0),
            0.0,
            30,
            37.0 * 0.02,
            BLACK,
        )
        .draw();

        if sim.hand_in_progress() {
            sim.continue_hand();
        }

        next_frame().await
    }
}
