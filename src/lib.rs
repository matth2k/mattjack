#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs, unreachable_pub)]
/*!

A blackjack game

*/

pub mod anim;
pub mod graphics;
mod player;
pub mod shader;
pub use graphics::{Draw, Redrawable, Shader, ShaderLib};
pub use player::Player;

use anim::{Animate, Flick};
use graphics::{BorderedRoundedRectangle, Layer, Quad, StyledText, Text};
use macroquad::prelude::*;
use shoo::{Card, Hand, Suit};
use std::f32;
use std::ops::Deref;

const PAPER_COLOR: Color = Color::from_rgba(255, 255, 238, 255);

impl<'a, 'b> Redrawable<'a, 'b> for Card {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        _lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        let w = 2.5 * scale;
        let h = 3.5 * scale;
        let m = 0.1 * scale;
        let r = 0.125 * scale;
        let mut res = Layer::new();

        res.push(BorderedRoundedRectangle::new(
            pos.x,
            pos.y,
            w,
            h,
            r,
            0.0,
            PAPER_COLOR,
        ));

        let rank = self.rank().to_string();
        let suit = match self.suit() {
            Suit::Heart => "♥".to_string(),
            Suit::Diamond => "♦".to_string(),
            Suit::Spade => "♠".to_string(),
            Suit::Club => "♣".to_string(),
        };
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

impl Animate for Card {}

impl<'a, 'b> Redrawable<'a, 'b> for Hand {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        let mut res = Layer::new();
        let increment = vec2(1.0, -1.0) * scale;
        for (i, card) in self.into_iter().enumerate() {
            res.push(card.render(pos + increment * i as f32, scale, 0.0, lib));
        }

        res.rotate_about_center(rotation);
        Box::new(res)
    }
}

impl Animate for Hand {}

/// A hand that keeps track of the last card and animates it moving into the hand
#[derive(Default)]
pub struct AnimatedHand {
    hand: Hand,
    last: Option<Flick<Card>>,
    actual: Hand,
}

impl<'a, 'b> Redrawable<'a, 'b> for AnimatedHand {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        let mut res = Layer::new();
        let increment = vec2(1.0, -1.0) * scale;
        let hand = &self.hand;
        let shadow = lib.get("poker_drop_shadow");
        for (i, card) in hand.into_iter().enumerate() {
            if let Some(shader) = shadow {
                res.push(shader.render(pos + increment * i as f32, scale, 0.0, lib));
            }
            res.push(card.render(pos + increment * i as f32, scale, 0.0, lib));
        }
        if let Some(last) = &self.last {
            res.push(last.render(pos + increment * hand.len() as f32, scale, 0.0, lib));
        }

        res.rotate_about_center(rotation);
        Box::new(res)
    }
}

impl Animate for AnimatedHand {
    fn step_anim(&mut self, dt: f32) {
        if let Some(last) = &mut self.last {
            last.step_anim(dt);
        }
    }

    fn finished_anim(&self) -> bool {
        match &self.last {
            Some(last) => last.finished_anim(),
            None => true,
        }
    }
}

impl AnimatedHand {
    /// Insert a card into the hand with a displacement and time length for the animation
    pub fn insert(&mut self, card: Card, dx: Vec2, spins: usize, time: f32) {
        let end_rotation = spins as f32 * f32::consts::TAU;
        if let Some(c) = &self.last {
            self.hand.insert(**c);
        }
        self.last = Some(Flick::new(dx, Vec2::ZERO, 0.0, end_rotation, time, card));
        self.actual.insert(card);
    }

    /// Split a two card hand into separate animations
    pub fn split_anim(&self) -> Option<(AnimatedHand, AnimatedHand)> {
        if !self.actual.is_pair() {
            return None;
        }
        match self.actual.clone().split_hand() {
            Ok((h1, h2)) => {
                let flick = self.last.as_ref().unwrap();
                let c1 = h1.last().unwrap();
                let c2 = h2.last().unwrap();
                let mut a1 = AnimatedHand::default();
                let mut a2 = AnimatedHand::default();
                a1.last = Some(flick.new_like(c1));
                a1.hand = Hand::default();
                a1.actual = h1;
                a2.last = Some(flick.new_like(c2));
                a2.hand = Hand::default();
                a2.actual = h2;
                Some((a1, a2))
            }
            Err(_) => None,
        }
    }
}

impl Deref for AnimatedHand {
    type Target = Hand;

    fn deref(&self) -> &Self::Target {
        &self.actual
    }
}

/// A quad with all four suits in it
pub type TextQuad = Quad<StyledText, StyledText, StyledText, StyledText>;

/// Create a quad with all four suits
pub fn suit_quad(font_size: u16, color: Color) -> TextQuad {
    let suits = [
        "♥".to_string(),
        "♦".to_string(),
        "♠".to_string(),
        "♣".to_string(),
    ];

    let spacing = font_size as f32 * 0.5;
    let [tl, tr, bl, br] = suits.map(|s| StyledText::new(s, font_size, color));
    Quad::new(spacing, tl, tr, bl, br)
}
