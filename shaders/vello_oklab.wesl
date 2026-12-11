import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::color_operations::{srgb_to_linear, linear_rgb_to_oklab};

@group(0) @binding(0) var canvas: texture_2d<f32>;
@group(0) @binding(1) var canvas_sampler: sampler;

@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let color = textureSample(canvas, canvas_sampler, in.uv);
    if color.a == 0.0 { return vec4(0.0); }
    let straight = color.rgb / color.a;
    @if(CANVAS_OKLAB)
    let rgb = linear_rgb_to_oklab(srgb_to_linear(straight));
    @elif(CANVAS_SRGB)
    let rgb = straight;
    @else
    let rgb = srgb_to_linear(straight);
    return vec4(rgb, color.a);
}
