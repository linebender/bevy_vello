#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::color_operations::{srgb_to_linear, linear_rgb_to_oklab}

@group(0) @binding(0) var canvas: texture_2d<f32>;
@group(0) @binding(1) var canvas_sampler: sampler;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(canvas, canvas_sampler, in.uv);
    return vec4(linear_rgb_to_oklab(srgb_to_linear(color.rgb)), color.a);
}
