//! Draws the whole world with one pipeline and one instanced draw call: every segment of
//! every organism is one instance of a quad.
//!
//! * The CPU uploads the segments once per published simulation frame. Every display frame
//!   only changes uniforms: the view and `progress`, which goes from 0 (where the organisms
//!   were in the frame drawn before) to 1 (where they are now) until the next frame arrives.
//!   The vertex shader moves and turns each segment back by what is left of its organism's
//!   motion, so organisms glide between simulation frames at no CPU cost.
//! * Segments have a thickness in world units, like the Java program's lines under its zoom:
//!   zoomed in, an organism's lines get thicker with it instead of staying hairlines.
//!   Zoomed out they never get thinner than about a pixel, so organisms stay visible.
use crate::sim_thread::Instance;
use macroquad::miniquad::*;

const VERTEX: &str = r#"#version 100
attribute vec2 corner;   // x: 0 = first end, 1 = second end; y: -1 or 1 = side
attribute vec2 p1;
attribute vec2 p2;
attribute vec2 center;
attribute vec2 motion;
attribute float turn;
attribute vec4 color0;
uniform vec4 view;       // pixels per world unit in x and y, world x and y at the middle
uniform vec4 extra;      // progress, half line width in pixels, half viewport size in pixels
varying lowp vec4 color;

vec2 glide(vec2 p) {
    float back = 1.0 - extra.x;
    float a = -turn * back;
    vec2 r = p - center;
    return center - motion * back + vec2(r.x * cos(a) - r.y * sin(a), r.x * sin(a) + r.y * cos(a));
}

void main() {
    // The two ends in pixels from the middle of the window.
    vec2 a = (glide(p1) - view.zw) * view.xy;
    vec2 b = (glide(p2) - view.zw) * view.xy;
    vec2 d = b - a;
    float len = length(d);
    vec2 dir = len > 0.0001 ? d / len : vec2(1.0, 0.0);
    vec2 normal = vec2(-dir.y, dir.x);
    float hw = extra.y;
    // Square caps: the quad reaches half a width beyond each end, so joints look closed and
    // a zero-length segment is a square dot.
    vec2 p = mix(a, b, corner.x) + dir * hw * (corner.x * 2.0 - 1.0) + normal * hw * corner.y;
    gl_Position = vec4(p / extra.zw, 0.0, 1.0);
    color = color0 / 255.0;
}"#;

const FRAGMENT: &str = r#"#version 100
varying lowp vec4 color;
void main() {
    gl_FragColor = color;
}"#;

#[repr(C)]
struct Uniforms {
    view: [f32; 4],
    extra: [f32; 4],
}

pub struct WorldRenderer {
    pipeline: Pipeline,
    quad: BufferId,
    indices: BufferId,
    instances: BufferId,
    capacity: usize,
    count: usize,
}

/// Thickness of an organism's lines in world units (Java draws them one pixel wide at zoom 1).
pub const LINE_WIDTH: f32 = 1.0;
/// Lines never get thinner than this many pixels.
pub const MIN_WIDTH_PX: f32 = 1.25;

impl WorldRenderer {
    pub fn new(ctx: &mut dyn RenderingBackend) -> WorldRenderer {
        let shader = ctx
            .new_shader(
                ShaderSource::Glsl { vertex: VERTEX, fragment: FRAGMENT },
                ShaderMeta {
                    images: vec![],
                    uniforms: UniformBlockLayout {
                        uniforms: vec![
                            UniformDesc::new("view", UniformType::Float4),
                            UniformDesc::new("extra", UniformType::Float4),
                        ],
                    },
                },
            )
            .expect("compile the organisms shader");
        let pipeline = ctx.new_pipeline(
            &[
                BufferLayout::default(),
                BufferLayout { step_func: VertexStep::PerInstance, ..Default::default() },
            ],
            &[
                VertexAttribute::with_buffer("corner", VertexFormat::Float2, 0),
                VertexAttribute::with_buffer("p1", VertexFormat::Float2, 1),
                VertexAttribute::with_buffer("p2", VertexFormat::Float2, 1),
                VertexAttribute::with_buffer("center", VertexFormat::Float2, 1),
                VertexAttribute::with_buffer("motion", VertexFormat::Float2, 1),
                VertexAttribute::with_buffer("turn", VertexFormat::Float1, 1),
                VertexAttribute::with_buffer("color0", VertexFormat::Byte4, 1),
            ],
            shader,
            PipelineParams::default(),
        );
        let corners: [[f32; 2]; 4] = [[0.0, -1.0], [0.0, 1.0], [1.0, -1.0], [1.0, 1.0]];
        let quad = ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Immutable, BufferSource::slice(&corners));
        let idx: [u16; 6] = [0, 1, 2, 2, 1, 3];
        let indices = ctx.new_buffer(BufferType::IndexBuffer, BufferUsage::Immutable, BufferSource::slice(&idx));
        let capacity = 1 << 16;
        let instances =
            ctx.new_buffer(BufferType::VertexBuffer, BufferUsage::Stream, BufferSource::empty::<Instance>(capacity));
        WorldRenderer { pipeline, quad, indices, instances, capacity, count: 0 }
    }

    /// Uploads a new frame's segments.
    pub fn upload(&mut self, ctx: &mut dyn RenderingBackend, instances: &[Instance]) {
        if instances.len() > self.capacity {
            ctx.delete_buffer(self.instances);
            self.capacity = instances.len().next_power_of_two();
            self.instances = ctx.new_buffer(
                BufferType::VertexBuffer,
                BufferUsage::Stream,
                BufferSource::empty::<Instance>(self.capacity),
            );
        }
        if !instances.is_empty() {
            ctx.buffer_update(self.instances, BufferSource::slice(instances));
        }
        self.count = instances.len();
    }

    /// `zoom`: pixels per world unit; `middle`: the world point at the middle of the
    /// window; `size`: the window in pixels.
    pub fn draw(&self, ctx: &mut dyn RenderingBackend, zoom: f32, middle: [f32; 2], size: [f32; 2], progress: f32) {
        if self.count == 0 {
            return;
        }
        let width_px = (zoom * LINE_WIDTH).max(MIN_WIDTH_PX);
        ctx.apply_pipeline(&self.pipeline);
        ctx.begin_default_pass(PassAction::Nothing);
        ctx.apply_bindings(&Bindings {
            vertex_buffers: vec![self.quad, self.instances],
            index_buffer: self.indices,
            images: vec![],
        });
        ctx.apply_uniforms(UniformsSource::table(&Uniforms {
            // Clip space has y up; the world's y axis points down.
            view: [zoom, -zoom, middle[0], middle[1]],
            extra: [progress, width_px * 0.5, size[0] * 0.5, size[1] * 0.5],
        }));
        ctx.draw(0, 6, self.count as i32);
        ctx.end_render_pass();
    }
}
