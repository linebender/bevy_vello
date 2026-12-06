#import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput
#import bevy_render::color_operations::{linear_to_srgb, srgb_to_linear, linear_rgb_to_oklab, oklab_to_linear_rgb}

@group(0) @binding(0) var camera_output: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

// Camera blending associates RGB with alpha. Vello image brushes use straight alpha.
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureSample(camera_output, image_sampler, in.uv);
    if c.a == 0.0 || c.a == 1.0 { return c; }
#ifdef CAMERA_SRGB
    let rgb = srgb_to_linear(linear_to_srgb(c.rgb) / c.a);
#else ifdef CAMERA_OKLAB
    let rgb = oklab_to_linear_rgb(linear_rgb_to_oklab(c.rgb) / c.a);
#else
    let rgb = c.rgb / c.a;
#endif
    return vec4(rgb, c.a);
}
