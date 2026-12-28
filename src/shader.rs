/*!

  Redrawables with custom shaded materials

*/

use crate::graphics::Rectangle;
use crate::{Draw, Redrawable, Shader, ShaderLib};
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};
use macroquad::prelude::*;
use std::collections::HashMap;

/// Default Vertex GLSL shader for all materials.
const VERTEX: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;

    varying lowp vec2 pos;
    varying lowp vec4 color;

    uniform mat4 Model;
    uniform mat4 Projection;

    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        color = color0 / 255.0;
        // Output pos from 0.0 to 1.0. Top-left is (0.0, 0.0).
        pos = vec2(gl_Position.x * 0.5 + 0.5, -gl_Position.y * 0.5 + 0.5);
    }"#;

/// Initialize a GLSL fragment shader into a material
fn compile_fragment(fragment: &str, uniforms: Vec<UniformDesc>) -> Material {
    load_material(
        ShaderSource::Glsl {
            vertex: VERTEX,
            fragment,
        },
        MaterialParams {
            uniforms,
            pipeline_params: PipelineParams {
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .expect("Failed to init drop shadow shader")
}

struct TexturedDraw<'a> {
    material: &'a Material,
    vec2_uniforms: HashMap<String, Vec2>,
    float_uniforms: HashMap<String, f32>,
    draw: Box<dyn Draw + 'a>,
}

impl<'a> TexturedDraw<'a> {
    fn new<'b: 'a, T: Draw + 'b>(material: &'a Material, draw: T) -> Self {
        Self {
            material,
            vec2_uniforms: HashMap::new(),
            float_uniforms: HashMap::new(),
            draw: Box::new(draw),
        }
    }

    fn set_vec2_uniform(&mut self, name: String, value: Vec2) {
        self.vec2_uniforms.insert(name, value);
    }

    fn set_float_uniform(&mut self, name: String, value: f32) {
        self.float_uniforms.insert(name, value);
    }
}

impl<'a> Draw for TexturedDraw<'a> {
    fn center(&self) -> Vec2 {
        self.draw.center()
    }

    fn half_extents(&self) -> Vec2 {
        self.draw.half_extents()
    }

    fn rotate(&mut self, point: Vec2, angle: f32) {
        self.draw.rotate(point, angle);
        if let Some(ang) = self.float_uniforms.get_mut("u_angle") {
            *ang += angle;
        }
        if let Some(ang) = self.float_uniforms.get_mut("u_rotation") {
            *ang += angle;
        }
        if let Some(center) = self.vec2_uniforms.get_mut("u_center") {
            let offset = *center - point;
            let ang = Vec2::from_angle(angle);
            let rotated = ang.rotate(offset);
            *center = point + rotated;
        }
    }

    fn color(&mut self, color: Color) {
        self.draw.color(color);
    }

    fn scale(&mut self, factor: f32) {
        self.draw.scale(factor);
        if let Some(scale) = self.float_uniforms.get_mut("u_scale") {
            *scale *= factor;
        }
    }

    fn translate(&mut self, dx: Vec2) {
        self.draw.translate(dx);
        if let Some(center) = self.vec2_uniforms.get_mut("u_center") {
            *center += dx;
        }
    }

    fn draw(&self) {
        for (name, value) in &self.vec2_uniforms {
            self.material.set_uniform(name, *value);
        }
        for (name, value) in &self.float_uniforms {
            self.material.set_uniform(name, *value);
        }
        gl_use_material(self.material);
        self.draw.draw();
        gl_use_default_material();
    }
}

/// A GLSL shader for drop shadows on playing cards
pub struct CardShadowShader {
    material: Material,
    area: Vec2,
    softness: f32,
    offset: f32,
    color: Color,
}

impl CardShadowShader {
    const FRAGMENT: &str = r#"#version 100
    precision lowp float;
    varying lowp vec4 color;
    varying lowp vec2 pos;

    uniform lowp float u_angle;
    uniform lowp vec2 u_center;
    uniform lowp vec2 u_offset;
    uniform lowp vec2 u_resolution;
    uniform lowp float u_scale;
    uniform lowp float u_softness;

    vec2 rotate(vec2 point, vec2 center, float angle) {
        float s = sin(angle);
        float c = cos(angle);
        mat2 rot = mat2(c, -s, s, c);
        return rot * (point - center);
    }

    vec2 absolutePos(vec2 pos) {
        return pos * u_resolution;
    }

    vec2 cardDiagonal() {
        return vec2(2.5, 3.5) * u_scale;
    }

    float sdfCard(vec2 p) {
        vec2 b = cardDiagonal() * 0.5;
        float r = 0.125 * u_scale;
        vec2 q = abs(p) - b + r;
        return length(max(q, 0.0)) + min(max(q.x, q.y), 0.0) - r;
    }

    float calcAlpha(vec2 p) {
        float dist = sdfCard(rotate(absolutePos(pos), u_center + u_offset, u_angle));
        float t = dist / u_softness;
        return 1.0 - smoothstep(0.0, 1.0, t);
    }

    void main() {
        gl_FragColor = vec4(color.rgb , calcAlpha(pos) * color.a);
    }"#;

    fn init_material() -> Material {
        compile_fragment(
            Self::FRAGMENT,
            vec![
                UniformDesc::new("u_angle", UniformType::Float1),
                UniformDesc::new("u_center", UniformType::Float2),
                UniformDesc::new("u_offset", UniformType::Float2),
                UniformDesc::new("u_resolution", UniformType::Float2),
                UniformDesc::new("u_scale", UniformType::Float1),
                UniformDesc::new("u_softness", UniformType::Float1),
            ],
        )
    }

    /// Create a new drop shadow shader with the given parameters
    pub fn new(color: Color, softness: f32, offset: f32, angle: f32, screen_res: Vec2) -> Self {
        let material = Self::init_material();
        let voffset = Vec2::from_angle(angle) * offset;
        material.set_uniform("u_offset", voffset);
        material.set_uniform("u_resolution", screen_res);
        material.set_uniform("u_softness", softness);
        Self {
            material,
            area: vec2(2.5, 3.5),
            softness,
            offset,
            color,
        }
    }

    /// Rotate the light direction by ang
    pub fn set_light_pos(&self, ang: f32) {
        let offset = Vec2::from_angle(ang) * self.offset;
        self.material.set_uniform("u_offset", offset);
    }
}

impl<'a> Redrawable<'a, 'a> for CardShadowShader {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        _lib: &ShaderLib<'a>,
    ) -> Box<dyn Draw + 'a> {
        let extra = self.softness + self.offset;
        let mut draw = TexturedDraw::new(
            &self.material,
            Rectangle::new(
                pos.x,
                pos.y,
                self.area.x * scale + extra * 2.0,
                self.area.y * scale + extra * 2.0,
                rotation,
                self.color,
            ),
        );

        draw.set_float_uniform("u_angle".to_string(), rotation);
        draw.set_vec2_uniform("u_center".to_string(), pos);
        draw.set_float_uniform("u_scale".to_string(), scale);

        Box::new(draw)
    }
}

impl<'a> Shader<'a> for CardShadowShader {
    fn material(&'a self) -> &'a Material {
        &self.material
    }
}
