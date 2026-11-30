#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs, unreachable_pub)]
/*!

A blackjack game

*/

pub mod graphics;
pub use graphics::{Draw, Redrawable};

use graphics::{BorderedRoundedRectangle, DrawVec, Text};
use macroquad::prelude::*;
use shoo::{Card, Hand, Suit};

impl Redrawable for Card {
    fn render(&self, pos: Vec2, scale: f32, rotation: f32) -> Box<dyn Draw> {
        let w = 2.5 * scale;
        let h = 3.5 * scale;
        let m = 0.1 * scale;
        let r = 0.125 * scale;
        let mut res = DrawVec::new();

        res.push(BorderedRoundedRectangle::new(
            pos.x, pos.y, w, h, r, 0.0, WHITE,
        ));

        let rank = self.rank().to_string();
        let suit = self.suit().to_string();
        let font_color = match self.suit() {
            Suit::Heart | Suit::Diamond => RED,
            Suit::Spade | Suit::Club => BLACK,
        };

        let font_size = 32;
        let font_scale = 0.02 * scale;
        let font_len = font_size as f32 * font_scale / 2.0;
        let text_pos = pos - vec2(w / 2.0, h / 2.0) + vec2(m, m) + vec2(font_len, font_len);
        let text = Text::new(rank, text_pos, 0.0, font_size, font_scale, font_color);
        let text2 = text.new_like(suit, vec2(0.0, 1.1 * font_size as f32 * font_scale));
        res.push(text);
        res.push(text2);

        res.rotate_about_center(rotation);
        Box::new(res)
    }
}

impl Redrawable for Hand {
    fn render(&self, pos: Vec2, scale: f32, rotation: f32) -> Box<dyn Draw> {
        let mut res = DrawVec::new();
        let increment = vec2(1.0, -1.0) * scale;
        for (i, card) in self.into_iter().enumerate() {
            res.push(card.render(pos + increment * i as f32, scale, 0.0));
        }

        res.rotate_about_center(rotation);
        Box::new(res)
    }
}
