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
    let scale = 40.0;
    let mut rotation = 0.0;

    let mut shoe = Shoe::new(1);
    let mut prev = Vec::new();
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

        if is_key_down(KeyCode::RightControl) {
            rotation += 0.1;
        }

        if is_key_pressed(KeyCode::RightShift) {
            prev.push(((x, y), rotation, card));
            card = shoe.deal().unwrap();
            x += 12.0;
            y += 12.0;
        }

        for &(pos, rotation, card) in &prev {
            card.draw(pos, scale, rotation);
        }
        card.draw((x, y), scale, rotation);
        next_frame().await
    }
}
