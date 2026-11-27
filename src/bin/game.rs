use game::Drawable;
use macroquad::prelude::*;
use shoo::{Card, Shoe};

fn ace_of_spades() -> Card {
    Card::new(shoo::Suit::Spade, shoo::Rank::Ace)
}

#[macroquad::main("Game")]
async fn main() {
    let packaged = load_ttf_font("assets/Code2000-rdLO.ttf")
        .await
        .expect("Failed to load  packaged font");

    set_default_font(packaged);

    let mut x = screen_width() / 2.0;
    let mut y = screen_height() / 2.0;
    let mut rotation = 0.0;

    let mut shoe = Shoe::new(1);
    let mut card = shoe.deal().unwrap();

    loop {
        clear_background(LIGHTGRAY);

        if is_key_down(KeyCode::Right) {
            x += 2.0;
        }
        if is_key_down(KeyCode::Left) {
            x -= 2.0;
        }
        if is_key_down(KeyCode::Down) {
            y += 2.0;
        }
        if is_key_down(KeyCode::Up) {
            y -= 2.0;
        }

        if is_key_down(KeyCode::A) {
            rotation += 0.1;
        }

        if is_key_pressed(KeyCode::D) {
            card = shoe.deal().unwrap();
        }

        card.draw((x, y), 40.0, rotation);
        next_frame().await
    }
}
