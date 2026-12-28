/*!

  Redrawables with custom shaded materials

*/

use crate::graphics::Rectangle;
use crate::{Draw, Redrawable, Shader, ShaderLib};
use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};
use macroquad::prelude::*;
use shoo::Card;

/// Default Vertex GLSL shader for all materials.
const VERTEX: &str = r#"#version 100
    attribute vec3 position;
    attribute vec2 texcoord;
    attribute vec4 color0;

    varying lowp vec2 uv;
    varying lowp vec4 color;

    uniform mat4 Model;
    uniform mat4 Projection;

    void main() {
        gl_Position = Projection * Model * vec4(position, 1);
        color = color0 / 255.0;
        uv = texcoord;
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
    draw: Box<dyn Draw + 'a>,
}

impl<'a> TexturedDraw<'a> {
    fn new<'b: 'a, T: Draw + 'b>(material: &'a Material, draw: T) -> Self {
        Self {
            material,
            draw: Box::new(draw),
        }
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
        self.draw.rotate(point, angle)
    }

    fn color(&mut self, color: Color) {
        self.draw.color(color);
    }

    fn scale(&mut self, factor: f32) {
        self.draw.scale(factor);
    }

    fn translate(&mut self, dx: Vec2) {
        self.draw.translate(dx);
    }

    fn draw(&self) {
        gl_use_material(self.material);
        self.draw.draw();
        gl_use_default_material();
    }
}

/// A GLSL shader for drop shadows on playing cards
pub struct CardShadowShader {
    material: Material,
    area: Card,
    softness: f32,
}

impl CardShadowShader {
    const FRAGMENT: &str = r#"#version 100
    varying lowp vec4 color;
    varying lowp vec2 uv;

    uniform sampler2D Texture;
    uniform lowp vec4 test_color;

    void main() {
        lowp vec4 tcolor = texture2D(Texture, uv);
        gl_FragColor = vec4(test_color.rgb, tcolor.a * test_color.a);
    }"#;

    fn init_material() -> Material {
        compile_fragment(
            Self::FRAGMENT,
            vec![UniformDesc::new("test_color", UniformType::Float4)],
        )
    }

    /// Create a new drop shadow shader with the given parameters
    pub fn new(color: Color, softness: f32) -> Self {
        let material = Self::init_material();
        material.set_uniform("test_color", color);
        Self {
            material,
            area: Card::ace_of_spades(),
            softness,
        }
    }
}

impl<'a> Redrawable<'a, 'a> for CardShadowShader {
    fn render(
        &'a self,
        pos: Vec2,
        scale: f32,
        rotation: f32,
        lib: &ShaderLib<'a>,
    ) -> Box<dyn Draw + 'a> {
        let (tl, br) = self.area.render(pos, scale, rotation, lib).bounding_box();
        let center = (tl + br) / 2.0;

        Box::new(TexturedDraw::new(
            &self.material,
            Rectangle::new(
                center.x,
                center.y,
                br.x - tl.x + self.softness * 2.0,
                br.y - tl.y + self.softness * 2.0,
                0.0,
                WHITE,
            ),
        ))
    }
}

impl<'a> Shader<'a> for CardShadowShader {
    fn material(&'a self) -> &'a Material {
        &self.material
    }
}
