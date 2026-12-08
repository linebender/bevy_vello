import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;
import bevy_render::color_operations::{linear_to_srgb, srgb_to_linear, linear_rgb_to_oklab, oklab_to_linear_rgb};

@group(0) @binding(0) var camera_output: texture_2d<f32>;
@group(0) @binding(1) var image_sampler: sampler;

// Camera blending associates RGB with alpha. Vello image brushes use straight alpha.
@fragment
fn fragment(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let c = textureSample(camera_output, image_sampler, in.uv);
    // The main texture still stores RGB in the camera's compositing space.
    @if(CAMERA_MAIN_TEXTURE) {
        if c.a == 0.0 { return vec4(0.0); }
        let straight = c.rgb / c.a;
        @if(CAMERA_SRGB)
        let rgb = srgb_to_linear(straight);
        @elif(CAMERA_OKLAB)
        let rgb = oklab_to_linear_rgb(straight);
        @else
        let rgb = straight;
        return vec4(rgb, c.a);
    }
    @else {
        if c.a == 0.0 || c.a == 1.0 { return c; }
        @if(CAMERA_SRGB)
        let rgb = srgb_to_linear(linear_to_srgb(c.rgb) / c.a);
        @elif(CAMERA_OKLAB)
        let rgb = oklab_to_linear_rgb(linear_rgb_to_oklab(c.rgb) / c.a);
        @else
        let rgb = c.rgb / c.a;
        return vec4(rgb, c.a);
    }
}
