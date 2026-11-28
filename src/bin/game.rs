use game::{Draw, Redrawable};
use macroquad::prelude::*;
use shoo::{Bet, Card, Hand, Shoe, strategy::Decision, strategy::Strategy};

fn ace_of_spades() -> Card {
    Card::new(shoo::Suit::Spade, shoo::Rank::Ace)
}

struct Object {
    pos: Vec2,
    scale: f32,
    rotation: f32,
    card: Box<dyn Redrawable>,
}

impl Object {
    fn draw(&self) {
        let mut render = self.card.render(vec2(0.0, 0.0), 1.0, 0.0);
        render.translate(self.pos);
        render.scale(self.scale);
        render.rotate_about_center(self.rotation);

        render.draw();
        // self.card.render(self.pos, self.scale, self.rotation).draw();
    }

    fn rotate(&mut self, angle: f32) {
        self.rotation += angle;
    }

    fn scale(&mut self, factor: f32) {
        self.scale *= factor;
    }

    fn translate(&mut self, dx: Vec2) {
        self.pos += dx;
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

    fn insert<T: Redrawable + 'static>(&mut self, pos: Vec2, scale: f32, rotation: f32, card: T) {
        self.objects.push(Object {
            pos: pos + self.cursor,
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
    let mut skip = 0;
    let mut scale = 40.0;
    let mut rotation = 0.0;
    let mut xrotation = 0.0;

    let mut shoe = Shoe::new(2);
    let mut hands = Vec::new();
    let mut hand = Hand::default();

    loop {
        clear_background(LIGHTGRAY);

        if is_key_pressed(KeyCode::Space) {
            hand.insert(shoe.deal().unwrap());
        }

        if hand.is_soft() {
            xrotation += 0.1;
        } else if hand.is_pair() {
            xrotation += 0.3;
        } else {
            xrotation = 0.0;
        }

        if hand.busted() {
            hands.push(hand.clone());
            hand = Hand::default();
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

        if is_key_down(KeyCode::V) {
            scale *= 0.99;
        }

        if is_key_down(KeyCode::B) {
            scale *= 1.01;
        }

        if is_key_pressed(KeyCode::X) {
            skip = skip + 1;
        }

        if is_key_pressed(KeyCode::C) {
            hand = Hand::default();
            x = screen_width() / 2.5;
            y = screen_height() / 1.5;
            skip = 0;
            shoe = Shoe::new(2);
        }
        let mut game = Game {
            objects: Vec::new(),
            cursor: vec2(x, y),
        };

        let total = hands.iter().fold(hand.len(), |acc, hand| acc + hand.len());
        for (i, card) in hands
            .clone()
            .into_iter()
            .flatten()
            .chain(hand.clone())
            .cycle()
            .skip(skip)
            .take(total)
            .enumerate()
        {
            let factor = f32::ln(i as f32 + 2.0);
            game.insert(
                vec2(20.0 * factor * rotation, 20.0 * factor * rotation),
                scale * (1.0 - factor * rotation / 100.0),
                rotation * factor + xrotation,
                card,
            );
            game.move_cursor(24.0, -24.0);
        }
        game.draw();
        next_frame().await
    }
}
