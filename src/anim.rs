/*!

  Animate redrawables

*/

use crate::{Draw, Redrawable, ShaderLib};
use macroquad::prelude::*;
use std::ops::{Deref, DerefMut};

/// A trait for objects that can be animated.
/// Fulfilling Redrawable is required for deriving other Animations.
pub trait Animate: for<'a, 'b> Redrawable<'a, 'b> {
    /// Update the animation in seconds
    fn step_anim(&mut self, _dt: f32) {}

    /// Returns `true` if the animation is finished
    fn finished_anim(&self) -> bool {
        true
    }

    /// Steps and checks if the animation is finished
    fn step_and_check(&mut self, dt: f32) -> bool {
        let was_finished = self.finished_anim();
        self.step_anim(dt);
        !was_finished && self.finished_anim()
    }
}

/// 2nd order movement between two points emulating flicking a card
pub struct Flick<T: Animate> {
    start_pos: Vec2,
    end_pos: Vec2,
    cur_pos: Vec2,
    velocity_pos: f32,
    accel_pos: f32,
    end_rotation: f32,
    cur_rotation: f32,
    velocity_rotation: f32,
    accel_rotation: f32,
    obj: T,
}

impl<T: Animate> Deref for Flick<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.obj
    }
}

impl<T: Animate> DerefMut for Flick<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.obj
    }
}

impl<T: Animate> Flick<T> {
    /// Create a new animation between two points for `duration` seconds.
    /// The animation does not change directions.
    pub fn new(
        start_pos: Vec2,
        end_pos: Vec2,
        start_rotation: f32,
        end_rotation: f32,
        duration: f32,
        obj: T,
    ) -> Self {
        let diff = end_pos - start_pos;
        let vlen = diff.length();
        let velocity_pos = 2.0 * vlen / duration;
        let accel_pos = -0.975 * velocity_pos / duration;
        let velocity_rotation = 2.0 * (end_rotation - start_rotation) / duration;
        let accel_rotation = -0.975 * velocity_rotation / duration;
        Self {
            start_pos,
            end_pos,
            cur_pos: start_pos,
            velocity_pos,
            accel_pos,
            end_rotation,
            cur_rotation: start_rotation,
            velocity_rotation,
            accel_rotation,
            obj,
        }
    }

    /// Return a new flick with the same state but a different object
    pub fn new_like<U: Animate>(&self, obj: U) -> Flick<U> {
        Flick::<U> {
            start_pos: self.start_pos,
            end_pos: self.end_pos,
            cur_pos: self.cur_pos,
            velocity_pos: self.velocity_pos,
            accel_pos: self.accel_pos,
            end_rotation: self.end_rotation,
            cur_rotation: self.cur_rotation,
            velocity_rotation: self.velocity_rotation,
            accel_rotation: self.accel_rotation,
            obj,
        }
    }

    /// Get the unit vector in the direction of travel
    pub fn direction(&self) -> Vec2 {
        let dir = self.end_pos - self.start_pos;
        dir.normalize()
    }

    /// Returns true if the Flick is finished moving
    fn finished_translating(&self) -> bool {
        let dir = self.direction();
        let diff = self.end_pos - self.cur_pos;
        dir.dot(diff) < 0.0 || self.velocity_pos <= 0.0
    }

    /// Returns true if the Flick is finished rotating
    fn finished_rotating(&self) -> bool {
        self.cur_rotation >= self.end_rotation || self.velocity_rotation <= 0.0
    }
}

impl<'a, 'b, T: Animate> Redrawable<'a, 'b> for Flick<T> {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        self.obj.render(
            pos + self.cur_pos * scale,
            scale,
            rotation + self.cur_rotation,
            lib,
        )
    }
}

impl<T: Animate> Animate for Flick<T> {
    fn step_anim(&mut self, dt: f32) {
        self.obj.step_anim(dt);

        if !self.finished_translating() {
            let direction = self.direction();
            self.velocity_pos += self.accel_pos * dt;
            self.cur_pos += direction * self.velocity_pos * dt;
        } else {
            self.cur_pos = self.end_pos;
            self.velocity_pos = 0.0;
        }

        if !self.finished_rotating() {
            self.velocity_rotation += self.accel_rotation * dt;
            self.cur_rotation += self.velocity_rotation * dt;
        } else {
            self.cur_rotation = self.end_rotation;
            self.velocity_rotation = 0.0;
        }
    }

    fn finished_anim(&self) -> bool {
        self.finished_translating() && self.finished_rotating() && self.obj.finished_anim()
    }
}

/// A rumbling object
pub struct Rumble<T: Animate> {
    magnitude_x: f32,
    magnitude_y: f32,
    magnitude_r: f32,
    magnitude_s: f32,
    period_x: f32,
    period_y: f32,
    period_r: f32,
    period_s: f32,
    time: f32,
    pos: Vec2,
    rotation: f32,
    scale: f32,
    duration: f32,
    obj: T,
}

impl<T: Animate> Deref for Rumble<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.obj
    }
}

impl<T: Animate> DerefMut for Rumble<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.obj
    }
}

impl<T: Animate> Rumble<T> {
    /// Create a new rumbling object that expires after `duration` seconds.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        magnitude_x: f32,
        magnitude_y: f32,
        magnitude_r: f32,
        magnitude_s: f32,
        period_x: f32,
        period_y: f32,
        period_r: f32,
        period_s: f32,
        duration: f32,
        obj: T,
    ) -> Self {
        Self {
            magnitude_x,
            magnitude_y,
            magnitude_r,
            magnitude_s,
            period_x,
            period_y,
            period_r,
            period_s,
            time: 0.0,
            pos: Vec2::ZERO,
            rotation: 0.0,
            scale: 0.0,
            duration,
            obj,
        }
    }

    fn rng(&self) -> f32 {
        rand::gen_range(0.95, 1.05)
    }
}

impl<'a, 'b, T: Animate> Redrawable<'a, 'b> for Rumble<T> {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'b>,
    ) -> Box<dyn Draw + 'b> {
        self.obj.render(
            pos + self.pos * scale,
            scale * (1.0 + self.scale),
            rotation + self.rotation,
            lib,
        )
    }
}

impl<T: Animate> Animate for Rumble<T> {
    fn step_anim(&mut self, dt: f32) {
        self.obj.step_anim(dt);
        self.time += dt;

        if self.time >= self.duration {
            self.pos = Vec2::ZERO;
            self.rotation = 0.0;
            self.scale = 0.0;
            return;
        }

        let x = self.rng() * self.magnitude_x * f32::sin(self.period_x * self.time);
        let y = self.rng() * self.magnitude_y * f32::sin(self.period_y * self.time);
        self.pos = vec2(x, y);
        self.rotation = self.rng() * self.magnitude_r * f32::sin(self.period_r * self.time);
        self.scale = self.rng() * self.magnitude_s * f32::sin(self.period_s * self.time);
    }

    fn finished_anim(&self) -> bool {
        self.time >= self.duration && self.obj.finished_anim()
    }
}
