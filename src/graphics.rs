/*!

  Abstractions for drawable objects.

*/

use macroquad::prelude::*;

/// Implements a routine of draw calls compiled from an object with state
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

    /// Scale the call. **Must not affect the center**.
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

/// A group of objects anchored to the center of the first object inserted.
pub struct Layer {
    vec: Vec<Box<dyn Draw>>,
    /// Offset relative to the first inserted element
    offsets: Vec<Vec2>,
    init: Vec2,
}

impl Default for Layer {
    fn default() -> Self {
        Self::new()
    }
}

impl Layer {
    /// Create a new empty Layer
    pub fn new() -> Self {
        Self {
            vec: Vec::new(),
            offsets: Vec::new(),
            init: Vec2::ZERO,
        }
    }

    /// Push a new item into the Layer
    pub fn push<T: Draw + 'static>(&mut self, item: T) {
        if self.vec.is_empty() {
            self.offsets.push(Vec2::ZERO);
            self.init = item.center();
        } else {
            let new_center = item.center();
            let offset = new_center - self.init;
            self.offsets.push(offset);
        }

        self.vec.push(Box::new(item));
    }

    /// Return the number of items in the Layer
    pub fn len(&self) -> usize {
        self.vec.len()
    }

    /// Returns true if the Layer is empty
    pub fn is_empty(&self) -> bool {
        self.vec.is_empty()
    }
}

impl Draw for Layer {
    fn center(&self) -> Vec2 {
        // TODO(matth2k): calculate a bounding box
        self.init
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        for x in self.vec.iter_mut() {
            x.rotate(point, angle);
        }

        self.init = rotate_point(self.init, point, angle);

        for offset in self.offsets.iter_mut() {
            *offset = rotate_point(*offset, Vec2::ZERO, angle);
        }
    }

    fn color(&mut self, color: Color) {
        for x in self.vec.iter_mut() {
            x.color(color);
        }
    }

    fn scale(&mut self, factor: f32) {
        for (x, offset) in self.vec.iter_mut().zip(self.offsets.iter_mut()) {
            let old_offset = *offset;
            x.scale(factor);

            *offset *= factor;
            x.translate(*offset - old_offset);
        }
    }

    fn translate(&mut self, dx: Vec2) {
        for x in self.vec.iter_mut() {
            x.translate(dx);
        }
        self.init += dx;
    }

    fn draw(&self) {
        for x in &self.vec {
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

/// An empty drawable for clearing the background
#[derive(Clone, Copy)]
pub struct Background {
    pos: Vec2,
    color: Color,
}

impl Background {
    /// Create a new anchor at the given position
    pub fn new(x: f32, y: f32, color: Color) -> Self {
        Self {
            pos: vec2(x, y),
            color,
        }
    }
}

impl Draw for Background {
    fn center(&self) -> Vec2 {
        self.pos
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        self.pos = rotate_point(self.pos, point, angle);
    }

    fn color(&mut self, color: Color) {
        self.color = color;
    }

    fn scale(&mut self, factor: f32) {
        self.pos *= factor;
    }

    fn translate(&mut self, dx: Vec2) {
        self.pos += dx;
    }

    fn draw(&self) {
        clear_background(self.color);
    }
}

/// An empty drawable for anchoring
#[derive(Clone, Copy)]
pub struct Anchor {
    pos: Vec2,
}

impl Anchor {
    /// Create a new anchor at the given position
    pub fn new(x: f32, y: f32) -> Self {
        Self { pos: vec2(x, y) }
    }
}

impl Draw for Anchor {
    fn center(&self) -> Vec2 {
        self.pos
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        self.pos = rotate_point(self.pos, point, angle);
    }

    fn color(&mut self, _color: Color) {}

    fn scale(&mut self, factor: f32) {
        self.pos *= factor;
    }

    fn translate(&mut self, dx: Vec2) {
        self.pos += dx;
    }

    fn draw(&self) {}
}

/// An equilateral triangle
#[derive(Clone)]
pub struct Triangle {
    center: Vec2,
    color: Color,
    points: [Vec2; 3],
}

impl Triangle {
    /// Create a new triangle where `(x, y)` marks the center
    pub fn new(pos: Vec2, size: f32, rotation: f32, color: Color) -> Self {
        let center = pos;
        let r = size * (3.0_f32).sqrt() / 3.0;

        let points = [
            center + vec2(0.0, r),
            center + vec2(size / 2.0, -r / 2.0),
            center + vec2(-size / 2.0, -r / 2.0),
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

impl Draw for Triangle {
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
    }
}

/// A normal rectangle
#[derive(Clone)]
pub struct Rectangle {
    center: Vec2,
    color: Color,
    points: [Vec2; 4],
}

impl Rectangle {
    /// Create a new rectangle where `(x, y)` marks the center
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
pub struct RoundedRectangle {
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
    /// Create a new rounded rectangle where `(x, y)` marks the center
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

    /// Creates a differently sized rectangle offset to `self`
    pub fn new_like(&self, dx: Vec2, w: f32, h: f32, r: f32, color: Color) -> Self {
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

/// A rounded rectangle with a preset border
#[derive(Clone)]
pub struct BorderedRoundedRectangle {
    border: RoundedRectangle,
    inner: RoundedRectangle,
    border_width: f32,
    border_color: Color,
}

impl BorderedRoundedRectangle {
    /// Create a new rounded rectangle with a border where x, y marks the center
    pub fn new(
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
        let alpha = color.r;
        let bc = BLACK.with_alpha(alpha);
        self.border.color(bc);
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
pub struct Text {
    text: String,
    pos: Vec2,
    rotation: f32,
    font_size: u16,
    font_scale: f32,
    color: Color,
}

impl Text {
    /// Create a new text centered at `pos`
    pub fn new(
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

    /// Creates a new piece of text offset to `self` with the same parameters
    pub fn new_like(&self, text: String, dx: Vec2) -> Self {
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
        let center = get_text_center(
            &self.text,
            None,
            self.font_size,
            self.font_scale,
            self.rotation,
        );
        draw_text_ex(
            &self.text,
            self.pos.x - center.x,
            self.pos.y - center.y,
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
