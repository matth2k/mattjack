#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs, unreachable_pub)]
/*!

A blackjack game

*/

use macroquad::prelude::*;
use shoo::Card;

/// Implements a packaging of draw calls
pub trait Draw {
    /// Returns the center of the drawable
    fn center(&self) -> Vec2;

    /// Rotate the rectangle about another point
    fn rotate(&mut self, point: Vec2, angle: f32);

    /// Rotate the rectangle about its center
    fn rotate_about_center(&mut self, angle: f32) {
        self.rotate(self.center(), angle);
    }

    /// Color the call
    fn color(&mut self, color: Color);

    /// Scale the call
    fn scale(&mut self, factor: f32);

    /// Translate the call
    fn translate(&mut self, dx: Vec2);

    /// Execute the draw call
    fn draw(&self);
}

impl Draw for Box<dyn Draw> {
    fn center(&self) -> Vec2 {
        self.as_ref().center()
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        self.as_mut().rotate(point, angle);
    }

    fn color(&mut self, color: Color) {
        self.as_mut().color(color);
    }

    fn scale(&mut self, factor: f32) {
        self.as_mut().scale(factor);
    }

    fn translate(&mut self, dx: Vec2) {
        self.as_mut().translate(dx);
    }

    fn draw(&self) {
        self.as_ref().draw();
    }
}

impl<T: Draw> Draw for Vec<T> {
    fn center(&self) -> Vec2 {
        // Take the arithmetic center
        let sum = self.iter().fold(Vec2::ZERO, |acc, x| acc + x.center());
        sum / self.len() as f32
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        for x in self.iter_mut() {
            x.rotate(point, angle);
        }
    }

    fn color(&mut self, color: Color) {
        for x in self.iter_mut() {
            x.color(color);
        }
    }

    fn scale(&mut self, factor: f32) {
        for x in self.iter_mut() {
            x.scale(factor);
        }
    }

    fn translate(&mut self, dx: Vec2) {
        for x in self.iter_mut() {
            x.translate(dx);
        }
    }

    fn draw(&self) {
        for x in self {
            x.draw();
        }
    }
}

/// A trait for stateful elements to draw
pub trait Redrawable {
    /// Formulate a draw call for the current state of the object
    fn render(&self, pos: Vec2, scale: f32, rotation: f32) -> Box<dyn Draw>;
}

/// Rotate a point about another point
fn rotate_point(point: Vec2, origin: Vec2, angle: f32) -> Vec2 {
    let ang = Vec2::from_angle(angle);
    let translated = point - origin;
    let rot = translated.rotate(ang);
    rot + origin
}

/// My own rectangle class that can be rotated around an arbitrary point.
#[derive(Clone)]
struct Rectangle {
    center: Vec2,
    color: Color,
    points: [Vec2; 4],
}

impl Rectangle {
    fn new(x: f32, y: f32, width: f32, height: f32, rotation: f32, color: Color) -> Self {
        let center = vec2(x, y);

        let wh = width / 2.0;
        let hh = height / 2.0;

        let points = [
            vec2(x - wh, y - hh),
            vec2(x + wh, y - hh),
            vec2(x + wh, y + hh),
            vec2(x - wh, y + hh),
        ];

        let mut s = Self {
            center,
            color,
            points,
        };
        s.rotate_about_center(rotation);
        s
    }
}

impl Draw for Rectangle {
    fn center(&self) -> Vec2 {
        self.center
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        for p in self.points.iter_mut() {
            *p = rotate_point(*p, point, angle);
        }
        self.center = rotate_point(self.center, point, angle);
    }

    fn color(&mut self, color: Color) {
        self.color = color;
    }

    fn scale(&mut self, factor: f32) {
        let center = self.center;
        for p in self.points.iter_mut() {
            *p = center + (*p - center) * factor;
        }
    }

    fn translate(&mut self, dx: Vec2) {
        for p in self.points.iter_mut() {
            *p += dx;
        }
        self.center += dx;
    }

    fn draw(&self) {
        draw_triangle(self.points[0], self.points[1], self.points[2], self.color);
        draw_triangle(self.points[0], self.points[2], self.points[3], self.color);
    }
}

/// A rectangle with rounded corners
#[derive(Clone)]
struct RoundedRectangle {
    center: Vec2,
    color: Color,
    rotation: f32,
    width: f32,
    height: f32,
    rects: [Rectangle; 3],
    corners: [Vec2; 4],
    radius: f32,
}

impl RoundedRectangle {
    fn new(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        rotation: f32,
        color: Color,
    ) -> Self {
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

        let rects = [
            Rectangle::new(x, y, width - 2.0 * radius, height, 0.0, color),
            Rectangle::new(x + dx, y, 2.0 * radius, height - 2.0 * radius, 0.0, color),
            Rectangle::new(x - dx, y, 2.0 * radius, height - 2.0 * radius, 0.0, color),
        ];

        let mut s = Self {
            center,
            color,
            width,
            height,
            rotation,
            rects,
            corners,
            radius,
        };
        s.rotate_about_center(rotation);
        s
    }

    fn new_like(&self, dx: Vec2, w: f32, h: f32, r: f32, color: Color) -> Self {
        Self::new(
            self.center.x + dx.x,
            self.center.y + dx.y,
            w,
            h,
            r,
            self.rotation,
            color,
        )
    }
}

impl Draw for RoundedRectangle {
    fn center(&self) -> Vec2 {
        self.center
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        for p in self.corners.iter_mut() {
            *p = rotate_point(*p, point, angle);
        }
        for r in self.rects.iter_mut() {
            r.rotate(point, angle);
        }
        self.center = rotate_point(self.center, point, angle);
        self.rotation += angle;
    }

    fn color(&mut self, color: Color) {
        self.color = color;
        for r in self.rects.iter_mut() {
            r.color(color);
        }
    }

    fn scale(&mut self, factor: f32) {
        let center = self.center;
        for p in self.corners.iter_mut() {
            *p = center + (*p - center) * factor;
        }

        // The side rectangles 2nd and 3rd need to move
        for r in self.rects.iter_mut() {
            let old_center = r.center();
            let new_center = center + (old_center - center) * factor;
            r.scale(factor);
            r.translate(new_center - old_center);
        }

        self.radius *= factor;
        self.width *= factor;
        self.height *= factor;
    }

    fn translate(&mut self, dx: Vec2) {
        for p in self.corners.iter_mut() {
            *p += dx;
        }
        for r in self.rects.iter_mut() {
            r.translate(dx);
        }
        self.center += dx;
    }

    fn draw(&self) {
        for r in &self.rects {
            r.draw();
        }
        for c in self.corners {
            draw_circle(c.x, c.y, self.radius, self.color);
        }
    }
}

/// A rounded rectangle with a border
#[derive(Clone)]
struct BorderedRoundedRectangle {
    border: RoundedRectangle,
    inner: RoundedRectangle,
    border_width: f32,
    border_color: Color,
}

impl BorderedRoundedRectangle {
    fn new(
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        rotation: f32,
        color: Color,
    ) -> Self {
        let border_width = radius / 2.5;
        let border_color = BLACK;

        let inner = RoundedRectangle::new(x, y, width, height, radius, rotation, color);
        let border = inner.new_like(
            Vec2::ZERO,
            width + 2.0 * border_width,
            height + 2.0 * border_width,
            radius + border_width,
            border_color,
        );

        Self {
            border,
            inner,
            border_width,
            border_color,
        }
    }
}

impl Draw for BorderedRoundedRectangle {
    fn center(&self) -> Vec2 {
        self.border.center()
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        self.border.rotate(point, angle);
        self.inner.rotate(point, angle);
    }

    fn color(&mut self, color: Color) {
        self.inner.color(color);
    }

    fn scale(&mut self, factor: f32) {
        self.inner.scale(factor);
        self.border_width *= factor;
        self.border = self.inner.new_like(
            Vec2::ZERO,
            self.inner.width + 2.0 * self.border_width,
            self.inner.height + 2.0 * self.border_width,
            self.inner.radius + self.border_width,
            self.border_color,
        );
    }

    fn translate(&mut self, dx: Vec2) {
        self.border.translate(dx);
        self.inner.translate(dx);
    }

    fn draw(&self) {
        self.border.draw();
        self.inner.draw();
    }
}

/// A text draw call
#[derive(Clone)]
struct Text {
    text: String,
    pos: Vec2,
    rotation: f32,
    font_size: u16,
    font_scale: f32,
    color: Color,
}

impl Text {
    fn new(
        text: String,
        pos: Vec2,
        rotation: f32,
        font_size: u16,
        font_scale: f32,
        color: Color,
    ) -> Self {
        let mut s = Self {
            text,
            pos,
            rotation: 0.0,
            font_size,
            font_scale,
            color,
        };
        s.rotate_about_center(rotation);
        s
    }

    fn new_like(&self, text: String, dx: Vec2) -> Self {
        Self {
            text,
            pos: self.pos + dx,
            rotation: self.rotation,
            font_size: self.font_size,
            font_scale: self.font_scale,
            color: self.color,
        }
    }
}

impl Draw for Text {
    fn center(&self) -> Vec2 {
        self.pos
            - get_text_center(
                &self.text,
                None,
                self.font_size,
                self.font_scale,
                self.rotation,
            )
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        self.pos = rotate_point(self.pos, point, angle);
        self.rotation += angle;
    }

    fn color(&mut self, color: Color) {
        self.color = color;
    }

    fn scale(&mut self, factor: f32) {
        self.font_scale *= factor;
    }

    fn translate(&mut self, dx: Vec2) {
        self.pos += dx;
    }

    fn draw(&self) {
        let center = self.center();
        draw_text_ex(
            &self.text,
            center.x,
            center.y,
            TextParams {
                font: None,
                font_size: self.font_size,
                font_scale: self.font_scale,
                rotation: self.rotation,
                color: self.color,
                font_scale_aspect: 1.0,
            },
        );
    }
}

impl Redrawable for Card {
    fn render(&self, pos: Vec2, scale: f32, rotation: f32) -> Box<dyn Draw> {
        let w = 2.5 * scale;
        let h = 3.5 * scale;
        let r = 0.125 * scale;
        let mut res: Vec<Box<dyn Draw>> = Vec::new();

        res.push(Box::new(BorderedRoundedRectangle::new(
            pos.x, pos.y, w, h, r, 0.0, WHITE,
        )));

        let rank = self.rank().to_string();
        let suit = self.suit().to_string();
        let font_color = match self.suit() {
            shoo::Suit::Heart | shoo::Suit::Diamond => RED,
            _ => BLACK,
        };

        let font_size = 32;
        let font_scale = 0.02 * scale;
        let text_pos = vec2(-w / 2.5, -h / 3.0);
        let text = Text::new(rank, pos + text_pos, 0.0, font_size, font_scale, font_color);
        let text2 = text.new_like(suit, vec2(0.0, 1.1 * font_size as f32 * font_scale));
        res.push(Box::new(text));
        res.push(Box::new(text2));

        let mut f = Box::new(res);
        f.rotate_about_center(rotation);
        f
    }
}
