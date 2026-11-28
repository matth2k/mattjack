#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs, unreachable_pub)]
/*!

A blackjack game

*/

use macroquad::prelude::*;
use shoo::Card;

/// A trait for 2D drawing onto the macroquad screen
pub trait Drawable {
    /// Draws the object to the screen
    fn draw(&self, pos: (f32, f32), scale: f32, rotation: f32);
}

/// Rotate a point about another point
fn rotate_point(point: Vec2, origin: Vec2, angle: f32) -> Vec2 {
    let ang = Vec2::from_angle(angle);
    let translated = point - origin;
    let rot = translated.rotate(ang);
    rot + origin
}

/// My own rectangle class that can be rotated around an arbitrary point.
struct Rectangle {
    center: Vec2,
    points: [Vec2; 4],
}

impl Rectangle {
    fn new(x: f32, y: f32, width: f32, height: f32, rotation: f32) -> Self {
        let center = vec2(x, y);

        let wh = width / 2.0;
        let hh = height / 2.0;

        let points = [
            vec2(x - wh, y - hh),
            vec2(x + wh, y - hh),
            vec2(x + wh, y + hh),
            vec2(x - wh, y + hh),
        ];

        let s = Self { center, points };
        s.rotate(center, rotation)
    }

    /// Rotate the rectangle about another point
    fn rotate(self, about: Vec2, angle: f32) -> Self {
        let points = self.points.map(|point| rotate_point(point, about, angle));

        Self {
            center: rotate_point(self.center, about, angle),
            points,
        }
    }

    /// Draw the rectangle as is, with a color
    fn draw(self, color: Color) {
        draw_triangle(self.points[0], self.points[1], self.points[2], color);
        draw_triangle(self.points[0], self.points[2], self.points[3], color);
    }
}

/// A rectangle with rounded corners
struct RoundedRectangle {
    center: Vec2,
    rects: Vec<Rectangle>,
    corners: [Vec2; 4],
    radius: f32,
}

impl RoundedRectangle {
    fn new(x: f32, y: f32, width: f32, height: f32, radius: f32, rotation: f32) -> Self {
        let radius = radius.min(width / 2.0).min(height / 2.0);

        let dx = width / 2.0 - radius;
        let dy = height / 2.0 - radius;
        let center = vec2(x, y);

        let corners = [
            vec2(x - dx, y - dy),
            vec2(x + dx, y - dy),
            vec2(x - dx, y + dy),
            vec2(x + dx, y + dy),
        ];

        let rects = vec![
            Rectangle::new(x, y, width - 2.0 * radius, height, 0.0),
            Rectangle::new(x + dx, y, 2.0 * radius, height - 2.0 * radius, 0.0),
            Rectangle::new(x - dx, y, 2.0 * radius, height - 2.0 * radius, 0.0),
        ];

        let s = Self {
            center,
            rects,
            corners,
            radius,
        };
        s.rotate(center, rotation)
    }

    /// Rotate the rectangle about another point
    fn rotate(self, about: Vec2, angle: f32) -> Self {
        let rects = self
            .rects
            .into_iter()
            .map(|r| r.rotate(about, angle))
            .collect();
        let corners = self
            .corners
            .map(|corner| rotate_point(corner, about, angle));

        Self {
            center: rotate_point(self.center, about, angle),
            rects,
            corners,
            ..self
        }
    }

    /// Draw the rectangle as is with a color
    fn draw(self, color: Color) {
        for rect in self.rects {
            rect.draw(color);
        }
        for corner in self.corners {
            draw_circle(corner.x, corner.y, self.radius, color);
        }
    }
}

fn draw_bordered_rounded_rec(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    rotation: f32,
    color: Color,
    border_color: Color,
    border_width: f32,
) {
    RoundedRectangle::new(
        x,
        y,
        w + 2.0 * border_width,
        h + 2.0 * border_width,
        r + border_width,
        rotation,
    )
    .draw(border_color);
    RoundedRectangle::new(x, y, w, h, r, rotation).draw(color);
}

impl Drawable for Card {
    fn draw(&self, pos: (f32, f32), scale: f32, rotation: f32) {
        let w = 2.5 * scale;
        let h = 3.5 * scale;
        let r = 0.125 * scale;

        draw_bordered_rounded_rec(pos.0, pos.1, w, h, r, rotation, WHITE, BLACK, r / 1.5);

        let rank = self.rank().to_string();
        let suit = self.suit().to_string();
        let font_color = match self.suit() {
            shoo::Suit::Heart | shoo::Suit::Diamond => RED,
            _ => BLACK,
        };

        let default_font = get_default_font();
        let font = Some(&default_font);
        let font_size = 32;
        let font_scale = 0.02 * scale;

        let text_pos = vec2(-w / 2.5, -h / 3.0);
        let ang = Vec2::from_angle(rotation);
        let text_pos = text_pos.rotate(ang);

        draw_text_ex(
            &rank,
            pos.0 + text_pos.x,
            pos.1 + text_pos.y,
            TextParams {
                font,
                font_size,
                font_scale,
                rotation,
                color: font_color,
                font_scale_aspect: 1.0,
            },
        );

        let text_pos = vec2(-w / 2.5, -h / 3.0 + 1.1 * font_size as f32 * font_scale);
        let ang = Vec2::from_angle(rotation);
        let text_pos = text_pos.rotate(ang);
        draw_text_ex(
            &suit,
            pos.0 + text_pos.x,
            pos.1 + text_pos.y,
            TextParams {
                font,
                font_size,
                font_scale,
                rotation,
                color: font_color,
                font_scale_aspect: 1.0,
            },
        );
    }
}
