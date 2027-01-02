#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs, unreachable_pub)]
/*!

A blackjack game

*/

pub mod anim;
pub mod graphics;
mod player;
pub mod shader;
pub use graphics::{Draw, Redrawable};
pub use player::Player;
pub use shader::{Shader, ShaderLib};

use anim::{Animate, Flick};
use graphics::{BorderedRoundedRectangle, Layer, Quad, StyledText, Text};
use macroquad::prelude::*;
use shoo::{Card, Hand, Rank, Suit};
use std::collections::VecDeque;
use std::f32;
use std::ops::Deref;

const PAPER_COLOR: Color = Color::from_rgba(255, 255, 238, 255);

fn suit_color(suit: Suit) -> Color {
    match suit {
        Suit::Heart | Suit::Diamond => Color::from_rgba(209, 23, 27, 255),
        Suit::Spade | Suit::Club => Color::from_rgba(16, 16, 16, 255),
    }
}

fn suit_text(suit: Suit) -> String {
    match suit {
        Suit::Heart => "♥".to_string(),
        Suit::Diamond => "♦".to_string(),
        Suit::Spade => "♠".to_string(),
        Suit::Club => "♣".to_string(),
    }
}

struct Pip {
    x: f32,
    y: f32,
    inverted: bool,
}

#[rustfmt::skip]
fn pip_layout(rank: Rank) -> &'static [Pip] {
    match rank {
        Rank::Ace | Rank::King | Rank::Queen | Rank::Jack => &[],
        Rank::Ten =>
            &[
            Pip {x: -1.0, y: -1.0, inverted: false}, Pip {x: 1.0, y: -1.0, inverted: false},
                            Pip {x: 0.0, y: -0.66, inverted: false},
            Pip {x: -1.0, y: -0.33, inverted: false}, Pip {x: 1.0, y: -0.33, inverted: false},
            Pip {x: -1.0, y: 0.33, inverted: true}, Pip {x: 1.0, y: 0.33, inverted: true},
                            Pip {x: 0.0, y: 0.66, inverted: true},
            Pip {x: -1.0, y: 1.0, inverted: true}, Pip {x: 1.0, y: 1.0, inverted: true},
            ],
        Rank::Nine =>
            &[
            Pip {x: -1.0, y: -1.0, inverted: false}, Pip {x: 1.0, y: -1.0, inverted: false},
            Pip {x: -1.0, y: -0.33, inverted: false}, Pip {x: 1.0, y: -0.33, inverted: false},
                                Pip {x: 0.0, y: 0.0, inverted: false},
            Pip {x: -1.0, y: 0.33, inverted: true}, Pip {x: 1.0, y: 0.33, inverted: true},
            Pip {x: -1.0, y: 1.0, inverted: true}, Pip {x: 1.0, y: 1.0, inverted: true},
            ],
        Rank::Eight =>
            &[
            Pip {x: -1.0, y: -1.0, inverted: false}, Pip {x: 1.0, y: -1.0, inverted: false},
                            Pip {x: 0.0, y: -0.5, inverted: false},
            Pip {x: -1.0, y: 0.0, inverted: false}, Pip {x: 1.0, y: 0.0, inverted: false},
                            Pip {x: 0.0, y: 0.5, inverted: true},
            Pip {x: -1.0, y: 1.0, inverted: true}, Pip {x: 1.0, y: 1.0, inverted: true}
            ],
        Rank::Seven =>
            &[
            Pip {x: -1.0, y: -1.0, inverted: false}, Pip {x: 1.0, y: -1.0, inverted: false},
                            Pip {x: 0.0, y: -0.5, inverted: false},
            Pip {x: -1.0, y: 0.0, inverted: false}, Pip {x: 1.0, y: 0.0, inverted: false},
            Pip {x: -1.0, y: 1.0, inverted: true}, Pip {x: 1.0, y: 1.0, inverted: true}
            ],
        Rank::Six =>
            &[
            Pip {x: -1.0, y: -1.0, inverted: false}, Pip {x: 1.0, y: -1.0, inverted: false},
            Pip {x: -1.0, y: 0.0, inverted: false}, Pip {x: 1.0, y: 0.0, inverted: false},
            Pip {x: -1.0, y: 1.0, inverted: true}, Pip {x: 1.0, y: 1.0, inverted: true}
            ],
        Rank::Five =>
            &[
            Pip {x: -1.0, y: -1.0, inverted: false}, Pip {x: 1.0, y: -1.0, inverted: false},
                            Pip {x: 0.0, y: 0.0, inverted: false},
            Pip {x: -1.0, y: 1.0, inverted: true}, Pip {x: 1.0, y: 1.0, inverted: true}
            ],
        Rank::Four =>
            &[
            Pip {x: -1.0, y: -1.0, inverted: false}, Pip {x: 1.0, y: -1.0, inverted: false},
            Pip {x: -1.0, y: 1.0, inverted: true}, Pip {x: 1.0, y: 1.0, inverted: true}
            ],
        Rank::Three =>
            &[
            Pip {x: 0.0, y: -1.0, inverted: false},
            Pip {x: 0.0, y: 0.0, inverted: false},
            Pip {x: 0.0, y: 1.0, inverted: true}
            ],
        Rank::Two =>
            &[
            Pip {x: 0.0, y: -1.0, inverted: false},
            Pip {x: 0.0, y: 1.0, inverted: true}
            ],
    }
}

impl<'a, 'b> Redrawable<'a, 'b> for Card {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        let w = 2.5 * scale;
        let h = 3.5 * scale;
        let m = 0.05 * scale;
        let r = 0.125 * scale;
        let mut res = Layer::new();

        if let Some(shadow) = lib.get("poker_drop_shadow") {
            res.push(shadow.render(pos, scale, 0.0, lib));
        }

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
        let suit = suit_text(self.suit());

        let font_color = suit_color(self.suit());
        let font_size = 32;
        let font_scale = 0.02 * scale;
        let font_len = font_size as f32 * font_scale / 2.0;
        let text_pos =
            pos - vec2(w / 2.0, h / 2.0) + vec2(0.5 * m, 2.0 * m) + vec2(0.66 * font_len, font_len);

        let mut rank = Text::new(
            rank,
            text_pos,
            0.0,
            font_size,
            0.75 * font_scale,
            font_color,
        );
        let mut suit = Text::new(
            suit,
            text_pos + vec2(0.0, 0.7 * font_size as f32 * font_scale),
            0.0,
            font_size,
            0.75 * 0.85 * font_scale,
            font_color,
        );
        res.push(rank.clone());
        res.push(suit.clone());

        rank.rotate(pos, f32::consts::PI);
        suit.rotate(pos, f32::consts::PI);
        res.push(rank);
        res.push(suit);

        let pip_width = w / 2.0 - 1.95 * font_len - 1.2 * m;
        let pip_height = h / 2.0 - 1.95 * font_len - 1.2 * m;

        // Now do the pips
        let suit = suit_text(self.suit());
        if matches!(
            self.rank(),
            Rank::Ace | Rank::King | Rank::Queen | Rank::Jack
        ) {
            res.push(Text::new(
                suit,
                pos,
                0.0,
                font_size * 3,
                font_scale * 0.8,
                font_color,
            ));
        } else {
            let layout = pip_layout(self.rank());
            for pip in layout {
                res.push(Text::new(
                    suit.clone(),
                    pos + vec2(pip.x * pip_width, pip.y * pip_height),
                    if pip.inverted { f32::consts::PI } else { 0.0 },
                    font_size,
                    font_scale,
                    font_color,
                ))
            }
        }

        res.rotate_about_center(rotation);

        if let Some(cushion) = lib.get("cushion") {
            for draw in res.iter_mut_boxed() {
                *draw = cushion.texturize(std::mem::take(draw));
            }
        }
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
    dealing: VecDeque<Flick<Card>>,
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
        let increment = vec2(0.8, -0.8) * scale;
        let hand = &self.hand;
        for (i, card) in hand.into_iter().enumerate() {
            res.push(card.render(pos + increment * i as f32, scale, 0.0, lib));
        }
        for card in self.dealing.iter() {
            res.push(card.render(pos + increment * hand.len() as f32, scale, 0.0, lib));
        }

        res.rotate_about_center(rotation);
        Box::new(res)
    }
}

impl Animate for AnimatedHand {
    fn step_anim(&mut self, dt: f32) {
        let mut fin = true;
        for card in self.dealing.iter_mut() {
            if fin || card.finished_anim() {
                card.step_anim(dt);
            }
            fin &= card.finished_anim();
        }

        if let Some(front) = self.dealing.front()
            && front.finished_anim()
            && self.dealing.len() > 1
        {
            let card = self.dealing.pop_front().unwrap();
            self.hand.insert(*card);
        }
    }

    fn finished_anim(&self) -> bool {
        self.dealing.iter().all(|card| card.finished_anim())
    }
}

impl AnimatedHand {
    /// Insert a card into the hand with a displacement and time length for the animation
    pub fn insert(&mut self, card: Card, dx: Vec2, spins: f32, time: f32) {
        let rotation = spins * f32::consts::TAU;
        self.dealing
            .push_back(Flick::new(dx, Vec2::ZERO, -rotation, 0.0, time, card));
        self.actual.insert(card);
    }

    /// Split a two card hand into separate animations
    pub fn split_anim(&self) -> Option<(AnimatedHand, AnimatedHand)> {
        if !self.actual.is_pair() {
            return None;
        }
        match self.actual.clone().split_hand() {
            Ok((h1, h2)) => {
                let flick = self.dealing.front().unwrap();
                let c1 = h1.last().unwrap();
                let c2 = h2.last().unwrap();
                let mut a1 = AnimatedHand::default();
                let mut a2 = AnimatedHand::default();
                a1.dealing = VecDeque::from([flick.new_like(c1)]);
                a1.hand = Hand::default();
                a1.actual = h1;
                a2.dealing = VecDeque::from([flick.new_like(c2)]);
                a2.hand = Hand::default();
                a2.actual = h2;
                Some((a1, a2))
            }
            Err(_) => None,
        }
    }

    /// Returns the number of cards that have been fully dealt into the hand
    pub fn num_dealt_cards(&self) -> usize {
        let mut count = self.hand.len();
        if self
            .dealing
            .front()
            .is_some_and(|card| card.finished_anim())
        {
            count += 1;
        }
        count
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
