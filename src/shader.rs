/*!

  Redrawables with custom shaded materials

*/

use crate::graphics::Rectangle;
use crate::{Draw, Redrawable};
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};
use macroquad::prelude::*;
use std::collections::HashMap;

/// A trait for redrawables with texture/material.
/// **Note:** Shaders are not always compatible with post-render scaling/rotation,
/// as often these parameters are baked into the shader uniforms.
pub trait Shader<'a>: Redrawable<'a, 'a> {
    /// Return the material used by this shader
    fn material(&'a self) -> &'a Material;

    /// Texturize a draw call using this shader's material
    fn texturize(&'a self, draw: Box<dyn Draw + 'a>) -> Box<dyn Draw + 'a> {
        Box::new(TexturedDraw::new(self.material(), draw))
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

/// Default Vertex GLSL shader for all materials.
/// Outputs (1) color, (2) text uv, and (3) relative position from 0.0 to 1.0.
const VERTEX: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;

    varying lowp vec2 pos;
    varying lowp vec2 uv;
    varying lowp vec4 color;

    uniform mat4 Model;
    uniform mat4 Projection;

    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        color = color0 / 255.0;
        uv = texcoord;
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

/// Reimplement a drawable with a custom shader material
struct TexturedDraw<'a> {
    material: &'a Material,
    vec2_uniforms: HashMap<String, Vec2>,
    float_uniforms: HashMap<String, f32>,
    draw: Box<dyn Draw + 'a>,
}

impl<'a> TexturedDraw<'a> {
    /// Port the draw call to one with a material.
    /// **You must provide the uniform values**
    ///
    /// # See also
    ///
    /// - [`TexturedDraw::set_vec2_uniform`]
    /// - [`TexturedDraw::set_float_uniform`]
    fn new<'b: 'a, T: Draw + 'b>(material: &'a Material, draw: T) -> Self {
        Self {
            material,
            vec2_uniforms: HashMap::new(),
            float_uniforms: HashMap::new(),
            draw: Box::new(draw),
        }
    }

    /// Set a vec2 valued uniform for the shader
    fn set_vec2_uniform(&mut self, name: String, value: Vec2) {
        self.vec2_uniforms.insert(name, value);
    }

    /// Set a float valued uniform for the shader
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
    varying lowp vec2 pos;
    varying lowp vec4 color;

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
        gl_FragColor = vec4(color.rgb, calcAlpha(pos) * color.a);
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

    /// Set the screen resolution for the shader
    pub fn set_screen_res(&self, res: Vec2) {
        self.material.set_uniform("u_resolution", res);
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

/// A GLSL shader for table felt
pub struct FeltShader {
    material: Material,
}

impl FeltShader {
    const FRAGMENT: &str = r#"#version 100
    precision highp float;

    varying lowp vec2 pos;
    varying lowp vec2 uv;
    varying lowp vec4 color;

    uniform sampler2D Texture;

    float rand(vec2 p) {
        return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
    }

    float noise(vec2 p) {
        vec2 i = floor(p);
        vec2 f = fract(p);

        f = smoothstep(0.0, 1.0, f);

        return mix(
            mix(rand(i), rand(i + vec2(1, 0)), f.x),
            mix(rand(i + vec2(0, 1)), rand(i + vec2(1, 1)), f.x),
            f.y
        );
    }

    void main() {
        vec2 p = gl_FragCoord.xy;

        // Individual grains
        float grain = rand(floor(p));

        // Short diagonal fibers
        vec2 q = mat2(0.8, 0.6, -0.6, 0.8) * p;
        float fibers = noise(q * vec2(1.2, 0.25));

        // Larger variations in the fabric
        float patches = noise(p * vec2(1.2, 1.0) * 0.012);

        float brightness = 1.0
            + (grain   - 0.5) * 0.09
            + (fibers  - 0.5) * 0.15
            + (patches - 0.5) * 0.06;

        brightness = brightness * smoothstep(1.0, 0.4, length(pos - vec2(0.5, 0.5)));

        vec4 tex = texture2D(Texture, uv);
        gl_FragColor = vec4(tex.rgb * color.rgb * brightness, tex.a * color.a);
    }"#;

    fn init_material() -> Material {
        compile_fragment(Self::FRAGMENT, vec![])
    }

    /// Create a new felt shader
    pub fn new() -> Self {
        let material = Self::init_material();
        Self { material }
    }
}

impl Default for FeltShader {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a> Redrawable<'a, 'a> for FeltShader {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        _lib: &ShaderLib<'a>,
    ) -> Box<dyn Draw + 'a> {
        Box::new(TexturedDraw::new(
            &self.material,
            Rectangle::new(pos.x, pos.y, scale, scale, rotation, WHITE),
        ))
    }
}

impl<'a> Shader<'a> for FeltShader {
    fn material(&'a self) -> &'a Material {
        &self.material
    }
}

/// A GLSL shader for sheen on card stock
pub struct SheenShader {
    material: Material,
}

impl SheenShader {
    const FRAGMENT: &str = r#"#version 100
    precision highp float;

    varying lowp vec2 pos;
    varying lowp vec2 uv;
    varying lowp vec4 color;

    uniform sampler2D Texture;
    uniform float u_angle;

    float rand(vec2 p) {
        return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453);
    }

    void main() {
        vec2 q = pos - vec2(0.5, 0.8);
        vec2 ang = vec2(cos(u_angle), sin(u_angle));
        float d = dot(q, ang);

        float sheen = exp(-d * d * 8.0);
        float brightness = mix(0.89, 1.0, sheen);

        float grain = (rand(floor(gl_FragCoord.xy)) - 0.5) * mix(0.0, 0.07, sheen);

        vec4 tex = texture2D(Texture, uv);
        gl_FragColor = vec4(tex.rgb * color.rgb * brightness + grain, tex.a * color.a);
    }"#;

    fn init_material() -> Material {
        compile_fragment(
            Self::FRAGMENT,
            vec![UniformDesc::new("u_angle", UniformType::Float1)],
        )
    }

    /// Create a new light sheen shader
    pub fn new(angle: f32) -> Self {
        let material = Self::init_material();
        material.set_uniform("u_angle", angle);
        Self { material }
    }

    /// Set the light angle for the sheen
    pub fn set_light_pos(&self, angle: f32) {
        self.material.set_uniform("u_angle", angle);
    }
}

impl<'a> Redrawable<'a, 'a> for SheenShader {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        _lib: &ShaderLib<'a>,
    ) -> Box<dyn Draw + 'a> {
        Box::new(TexturedDraw::new(
            &self.material,
            Rectangle::new(pos.x, pos.y, scale, scale, rotation, WHITE),
        ))
    }
}

impl<'a> Shader<'a> for SheenShader {
    fn material(&'a self) -> &'a Material {
        &self.material
    }
}
