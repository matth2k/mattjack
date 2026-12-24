/*!

  Abstractions for drawable objects.

*/

use macroquad::prelude::*;
use std::collections::HashMap;

/// Implements a routine of draw calls compiled from an object with state
pub trait Draw {
    /// Returns the center of the drawable
    fn center(&self) -> Vec2;

    /// Returns the half (width, height) of the drawable
    fn half_extents(&self) -> Vec2;

    /// Returns the axis-aligned top-left and bottom-right corners of the drawable
    fn bounding_box(&self) -> (Vec2, Vec2) {
        let center = self.center();
        (center - self.half_extents(), center + self.half_extents())
    }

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

/// Trait for signed distance field
pub trait SDF: Draw {
    /// Returns the signed distance from nearest edge.
    fn sdf(&self, point: Vec2) -> f32;
}

impl<'a> Draw for Box<dyn Draw + 'a> {
    fn center(&self) -> Vec2 {
        self.as_ref().center()
    }

    fn half_extents(&self) -> Vec2 {
        self.as_ref().half_extents()
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        self.as_ref().bounding_box()
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        self.as_mut().rotate(point, angle);
    }

    fn rotate_about_center(&mut self, angle: f32) {
        self.as_mut().rotate_about_center(angle);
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

/// Rotate a point about another point
fn rotate_point(point: Vec2, origin: Vec2, angle: f32) -> Vec2 {
    let ang = Vec2::from_angle(angle);
    let translated = point - origin;
    let rot = ang.rotate(translated);
    rot + origin
}

#[cfg(feature = "debug")]
/// Draw a bounding box for debugging
fn draw_box(bounding_box: (Vec2, Vec2)) {
    let (top_left, bottom_right) = bounding_box;
    let width = bottom_right.x - top_left.x;
    let height = bottom_right.y - top_left.y;
    draw_rectangle_lines(top_left.x, top_left.y, width, height, 1.0, RED);
}

/// A group of objects anchored to the center of the first object inserted.
pub struct Layer<'a> {
    vec: Vec<Box<dyn Draw + 'a>>,
    /// Offset relative to the first inserted element
    offsets: Vec<Vec2>,
    init: Vec2,
}

impl<'a> Default for Layer<'a> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Layer<'a> {
    /// Create a new empty Layer
    pub fn new() -> Self {
        Self {
            vec: Vec::new(),
            offsets: Vec::new(),
            init: Vec2::ZERO,
        }
    }

    /// Push a new item into the Layer
    pub fn push<'b: 'a, T: Draw + 'b>(&mut self, item: T) {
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

impl<'a> Draw for Layer<'a> {
    fn center(&self) -> Vec2 {
        self.init
    }

    fn half_extents(&self) -> Vec2 {
        let (top_left, bottom_right) = self.bounding_box();
        (bottom_right - top_left) / 2.0
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        if self.is_empty() {
            return (Vec2::ZERO, Vec2::ZERO);
        }

        let mut top_left = Vec2::new(f32::MAX, f32::MAX);
        let mut bottom_right = Vec2::new(f32::MIN, f32::MIN);

        for x in &self.vec {
            let (tl, br) = x.bounding_box();
            top_left.x = top_left.x.min(tl.x);
            top_left.y = top_left.y.min(tl.y);
            bottom_right.x = bottom_right.x.max(br.x);
            bottom_right.y = bottom_right.y.max(br.y);
        }

        (top_left, bottom_right)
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
        #[cfg(feature = "debug")]
        draw_box(self.bounding_box());
    }
}

/// A shader library that can create draws with lifetime as long as the data it owns
/// *Create this type outside the render loop.*
#[derive(Default)]
pub struct ShaderLib<'a> {
    map: HashMap<String, &'a dyn Shader<'a>>,
}

impl<'a> ShaderLib<'a> {
    /// Create a new empty ShaderLib
    pub fn new() -> Self {
        Self::default()
    }

    /// Insert a new shader into the library under the given name
    pub fn insert(&mut self, name: String, shader: &'a dyn Shader<'a>) {
        self.map.insert(name, shader);
    }

    /// Get a shader from the library by name
    pub fn get(&self, name: &str) -> Option<&'a dyn Shader<'a>> {
        self.map.get(name).copied()
    }
}

/// A trait for stateful elements with lifetime `'a` that can be drawn for lifetime `'b`.
pub trait Redrawable<'a, 'b> {
    /// Formulate a draw call for the current state of the object
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b>;
}

/// A trait for redrawables with texture/material.
/// **Note:** Shaders are not always compatible with post-render scaling/rotation,
/// as often these parameters are baked into the shader uniforms.
pub trait Shader<'a>: Redrawable<'a, 'a> {
    /// Return the material used by this shader
    fn material(&'a self) -> &'a Material;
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

    fn half_extents(&self) -> Vec2 {
        vec2(screen_width() / 2.0, screen_height() / 2.0)
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        (Vec2::ZERO, vec2(screen_width(), screen_height()))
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

    fn half_extents(&self) -> Vec2 {
        Vec2::ZERO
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

    fn half_extents(&self) -> Vec2 {
        let (top_left, bottom_right) = self.bounding_box();
        (bottom_right - top_left) / 2.0
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        let mut top_left = Vec2::new(f32::MAX, f32::MAX);
        let mut bottom_right = Vec2::new(f32::MIN, f32::MIN);

        for p in &self.points {
            top_left.x = top_left.x.min(p.x);
            top_left.y = top_left.y.min(p.y);
            bottom_right.x = bottom_right.x.max(p.x);
            bottom_right.y = bottom_right.y.max(p.y);
        }

        (top_left, bottom_right)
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
        #[cfg(feature = "debug")]
        draw_box(self.bounding_box());
    }
}

/// A normal rectangle
#[derive(Clone)]
pub struct Rectangle {
    center: Vec2,
    color: Color,
    rotation: f32,
    width: f32,
    height: f32,
    points: [Vec2; 4],
}

impl Rectangle {
    /// Create a new rectangle where `(x, y)` marks the center
    pub fn new(x: f32, y: f32, width: f32, height: f32, rotation: f32, color: Color) -> Self {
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
            rotation: 0.0,
            width,
            height,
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

    fn half_extents(&self) -> Vec2 {
        let (top_left, bottom_right) = self.bounding_box();
        (bottom_right - top_left) / 2.0
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        let mut top_left = Vec2::new(f32::MAX, f32::MAX);
        let mut bottom_right = Vec2::new(f32::MIN, f32::MIN);

        for p in &self.points {
            top_left.x = top_left.x.min(p.x);
            top_left.y = top_left.y.min(p.y);
            bottom_right.x = bottom_right.x.max(p.x);
            bottom_right.y = bottom_right.y.max(p.y);
        }

        (top_left, bottom_right)
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        for p in self.points.iter_mut() {
            *p = rotate_point(*p, point, angle);
        }
        self.center = rotate_point(self.center, point, angle);
        self.rotation += angle;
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
        #[cfg(feature = "debug")]
        draw_box(self.bounding_box());
    }
}

impl SDF for Rectangle {
    fn sdf(&self, point: Vec2) -> f32 {
        let relative = point - self.center;
        let unrotated = relative.rotate(Vec2::from_angle(-self.rotation));
        let half_extents = vec2(self.width / 2.0, self.height / 2.0);
        let d = unrotated.abs() - half_extents;
        d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0)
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
    pub fn new(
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

    fn half_extents(&self) -> Vec2 {
        let (top_left, bottom_right) = self.bounding_box();
        (bottom_right - top_left) / 2.0
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        let mut top_left = Vec2::new(f32::MAX, f32::MAX);
        let mut bottom_right = Vec2::new(f32::MIN, f32::MIN);

        for p in &self.corners {
            top_left.x = top_left.x.min(p.x - self.radius);
            top_left.y = top_left.y.min(p.y - self.radius);
            bottom_right.x = bottom_right.x.max(p.x + self.radius);
            bottom_right.y = bottom_right.y.max(p.y + self.radius);
        }

        (top_left, bottom_right)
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
        #[cfg(feature = "debug")]
        draw_box(self.bounding_box());
    }
}

impl SDF for RoundedRectangle {
    fn sdf(&self, point: Vec2) -> f32 {
        let relative = point - self.center;
        let unrotated = relative.rotate(Vec2::from_angle(-self.rotation));
        let half_extents = vec2(self.width / 2.0, self.height / 2.0);
        let d = unrotated.abs() - half_extents + self.radius;
        d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.0) - self.radius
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

    fn half_extents(&self) -> Vec2 {
        self.border.half_extents()
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        self.border.bounding_box()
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
        #[cfg(feature = "debug")]
        draw_box(self.bounding_box());
    }
}

impl SDF for BorderedRoundedRectangle {
    fn sdf(&self, point: Vec2) -> f32 {
        self.border.sdf(point)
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

    /// Returns the left baseline of the text
    fn left_baseline(&self) -> Vec2 {
        self.pos
            - get_text_center(
                &self.text,
                None,
                self.font_size,
                self.font_scale,
                self.rotation,
            )
    }

    /// Return a vector to the four corners
    fn corners(&self) -> [Vec2; 4] {
        let measure = measure_text(&self.text, None, self.font_size, self.font_scale);
        let left_baseline = self.left_baseline();
        let top_left =
            left_baseline + vec2(0.0, -measure.offset_y).rotate(Vec2::from_angle(self.rotation));
        [
            top_left,
            top_left + vec2(measure.width, 0.0).rotate(Vec2::from_angle(self.rotation)),
            top_left + vec2(0.0, measure.height).rotate(Vec2::from_angle(self.rotation)),
            top_left + vec2(measure.width, measure.height).rotate(Vec2::from_angle(self.rotation)),
        ]
    }
}

impl Draw for Text {
    fn center(&self) -> Vec2 {
        self.pos
    }

    fn half_extents(&self) -> Vec2 {
        let (top_left, bottom_right) = self.bounding_box();
        (bottom_right - top_left) / 2.0
    }

    fn bounding_box(&self) -> (Vec2, Vec2) {
        let corners = self.corners();

        let mut top_left = Vec2::new(f32::MAX, f32::MAX);
        let mut bottom_right = Vec2::new(f32::MIN, f32::MIN);
        for corner in corners {
            top_left.x = top_left.x.min(corner.x);
            top_left.y = top_left.y.min(corner.y);
            bottom_right.x = bottom_right.x.max(corner.x);
            bottom_right.y = bottom_right.y.max(corner.y);
        }
        (top_left, bottom_right)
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
        let left_baseline = self.left_baseline();
        draw_text_ex(
            &self.text,
            left_baseline.x,
            left_baseline.y,
            TextParams {
                font: None,
                font_size: self.font_size,
                font_scale: self.font_scale,
                rotation: self.rotation,
                color: self.color,
                font_scale_aspect: 1.0,
            },
        );
        #[cfg(feature = "debug")]
        draw_box(self.bounding_box());
    }
}

/// A piece of text with a preset font size and color
#[derive(Clone)]
pub struct StyledText {
    text: String,
    font_size: u16,
    color: Color,
}

impl StyledText {
    /// Create a new piece of text with a given font size and color
    pub fn new(text: String, font_size: u16, color: Color) -> Self {
        Self {
            text,
            font_size,
            color,
        }
    }
}

impl<'a, 'b> Redrawable<'a, 'b> for StyledText {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        _lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        Box::new(Text::new(
            self.text.clone(),
            pos,
            rotation,
            self.font_size,
            scale,
            self.color,
        ))
    }
}

/// Put four drawables into a 2x2 grid
#[derive(Clone)]
pub struct Quad<Q, R, S, T>
where
    for<'a, 'b> Q: Redrawable<'a, 'b> + Clone,
    for<'a, 'b> R: Redrawable<'a, 'b> + Clone,
    for<'a, 'b> S: Redrawable<'a, 'b> + Clone,
    for<'a, 'b> T: Redrawable<'a, 'b> + Clone,
{
    spacing: f32,
    top_left: Q,
    top_right: R,
    bottom_left: S,
    bottom_right: T,
}

impl<Q, R, S, T> Quad<Q, R, S, T>
where
    for<'a, 'b> Q: Redrawable<'a, 'b> + Clone,
    for<'a, 'b> R: Redrawable<'a, 'b> + Clone,
    for<'a, 'b> S: Redrawable<'a, 'b> + Clone,
    for<'a, 'b> T: Redrawable<'a, 'b> + Clone,
{
    /// Create a new quad with the given spacing and four drawables
    pub fn new(spacing: f32, top_left: Q, top_right: R, bottom_left: S, bottom_right: T) -> Self {
        Self {
            spacing,
            top_left,
            top_right,
            bottom_left,
            bottom_right,
        }
    }

    /// Repeat a quad pattern into a repeating 2x2 grid
    pub fn repeat(self) -> Quad<Self, Self, Self, Self> {
        Quad::new(
            self.spacing * 2.0,
            self.clone(),
            self.clone(),
            self.clone(),
            self,
        )
    }
}

impl<'a, 'b, Q, R, S, T> Redrawable<'a, 'b> for Quad<Q, R, S, T>
where
    for<'c, 'd> Q: Redrawable<'c, 'd> + Clone,
    for<'c, 'd> R: Redrawable<'c, 'd> + Clone,
    for<'c, 'd> S: Redrawable<'c, 'd> + Clone,
    for<'c, 'd> T: Redrawable<'c, 'd> + Clone,
{
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        let mut res = Layer::new();

        res.push(self.top_left.render(
            pos - vec2(self.spacing, self.spacing) * scale,
            scale,
            0.0,
            lib,
        ));
        res.push(self.top_right.render(
            pos + vec2(self.spacing, -self.spacing) * scale,
            scale,
            0.0,
            lib,
        ));
        res.push(self.bottom_left.render(
            pos + vec2(-self.spacing, self.spacing) * scale,
            scale,
            0.0,
            lib,
        ));
        res.push(self.bottom_right.render(
            pos + vec2(self.spacing, self.spacing) * scale,
            scale,
            0.0,
            lib,
        ));

        res.rotate_about_center(rotation);
        Box::new(res)
    }
}

/// A drop shadow effect for a drawable
pub struct DropShadow {
    samples: usize,
    softness: f32,
    color: Color,
    alpha: f32,
}

impl DropShadow {
    /// Create a new drop shadow effect with the given softness and color.
    /// The softness parameter controls how far the shadow extends from the object.
    /// Roughly, softness == scale is good.
    pub fn new(softness: f32, color: Color, alpha: f32) -> Self {
        Self {
            samples: 128,
            softness,
            color: color.with_alpha(1.0),
            alpha,
        }
    }
}

impl DropShadow {
    /// Apply the drop shadow effect to a drawable
    pub fn apply(&self, drawable: &dyn SDF) -> impl Draw + 'static {
        let mut layer = Layer::new();
        let draw_center = drawable.center();
        layer.push(Anchor::new(draw_center.x, draw_center.y));

        let (top_left, bottom_right) = drawable.bounding_box();
        let (top_left, bottom_right) = (
            top_left - vec2(self.softness, self.softness),
            bottom_right + vec2(self.softness, self.softness),
        );

        let step_x = (bottom_right - top_left).x / self.samples as f32;
        let step_y = (bottom_right - top_left).y / self.samples as f32;

        for i in 0..self.samples {
            for j in 0..self.samples {
                let offset = vec2(step_x * i as f32, step_y * j as f32);

                let pos = top_left + offset;
                let sdf = drawable.sdf(pos);
                if sdf < -self.softness * 0.1 {
                    continue;
                }

                // GPT suggested smoothing
                let t = (sdf / self.softness).clamp(0.0, 1.0);
                let smooth = t * t * (3.0 - 2.0 * t);
                let alpha = (1.0 - smooth) * 0.5 * self.alpha;

                let color = self.color.with_alpha(alpha);
                layer.push(Rectangle::new(pos.x, pos.y, step_x, step_y, 0.0, color));
            }
        }

        layer
    }
}
