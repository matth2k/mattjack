use game::Drawable;
use macroquad::prelude::*;
use shoo::{Bet, Card, Hand, Shoe, strategy::Decision, strategy::Strategy};

fn ace_of_spades() -> Card {
    Card::new(shoo::Suit::Spade, shoo::Rank::Ace)
}

struct Object {
    pos: (f32, f32),
    scale: f32,
    rotation: f32,
    card: Box<dyn Drawable>,
}

impl Object {
    fn draw(&self) {
        self.card.draw(self.pos, self.scale, self.rotation);
    }

    fn rotate(&mut self, angle: f32) {
        self.rotation += angle;
    }

    fn scale(&mut self, factor: f32) {
        self.scale *= factor;
    }

    fn translate(&mut self, dx: f32, dy: f32) {
        self.pos.0 += dx;
        self.pos.1 += dy;
    }
}

struct Game {
    objects: Vec<Object>,
    cursor: Vec2,
}

impl Game {
    fn draw(&self) {
        for object in &self.objects {
            object.draw();
        }
    }

    fn insert<T: Drawable + 'static>(
        &mut self,
        pos: (f32, f32),
        scale: f32,
        rotation: f32,
        card: T,
    ) {
        self.objects.push(Object {
            pos: (pos.0 + self.cursor.x, pos.1 + self.cursor.y),
            scale,
            rotation,
            card: Box::new(card),
        });
    }

    fn move_cursor(&mut self, dx: f32, dy: f32) {
        self.cursor.x += dx;
        self.cursor.y += dy;
    }

    fn clear(&mut self, cursor: Vec2) {
        self.objects.clear();
        self.cursor = cursor;
    }
}

#[macroquad::main("Game")]
async fn main() {
    let packaged = load_ttf_font("assets/Code2000-rdLO.ttf")
        .await
        .expect("Failed to load  packaged font");

    set_default_font(packaged);

    let mut x = screen_width() / 2.5;
    let mut y = screen_height() / 1.5;
    let scale = 40.0;
    let mut rotation = 0.0;

    let mut shoe = Shoe::new(1);
    let mut hand = Hand::default();

    loop {
        clear_background(LIGHTGRAY);

        if is_key_pressed(KeyCode::Space) {
            hand.insert(shoe.deal().unwrap());
        }

        if is_key_down(KeyCode::R) {
            rotation += 0.05;
        }

        if is_key_down(KeyCode::E) {
            rotation -= 0.05;
        }

        if is_key_down(KeyCode::W) {
            y -= 2.0;
        }

        if is_key_down(KeyCode::S) {
            y += 2.0;
        }

        if is_key_down(KeyCode::A) {
            x -= 2.0;
        }

        if is_key_down(KeyCode::D) {
            x += 2.0;
        }
        let mut game = Game {
            objects: Vec::new(),
            cursor: vec2(x, y),
        };
        for (i, card) in hand.clone().into_iter().enumerate() {
            let factor = f32::ln(i as f32 + 2.0);
            game.insert(
                (20.0 * factor * rotation, 20.0 * factor * rotation),
                scale,
                rotation * factor,
                card,
            );
            game.move_cursor(12.0, -12.0);
        }
        game.draw();
        next_frame().await
    }
}
