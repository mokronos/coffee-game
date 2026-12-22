// Multiplies the light of the hour and of the lamps onto the finished picture.

struct Light {
    ambient: vec4<f32>,
    // x, y, radius, unused
    lamps: array<vec4<f32>, 32>,
    // strength of the lamps, time
    state: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> light: Light;

const BAYER = array<f32, 16>(0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.);
const WARM = vec3<f32>(1.0, 0.74, 0.4);
const STEPS = 7.0;

@fragment
fn fragment(@location(0) world_position: vec4<f32>) -> @location(0) vec4<f32> {
    let texel = floor(world_position.xy);
    var glow = 0.0;
    for (var i = 0; i < 32; i++) {
        let lamp = light.lamps[i];
        if lamp.z > 0.0 {
            let flicker = 1.0 + 0.03 * sin(light.state.y * 2.3 + f32(i) * 1.7);
            let near = clamp(1.0 - distance(texel, lamp.xy) / (lamp.z * flicker), 0.0, 1.0);
            glow += near * near * (3.0 - 2.0 * near);
        }
    }
    let cell = vec2<u32>(vec2<i32>(texel) & vec2<i32>(3, 3));
    let dither = (BAYER[cell.y * 4u + cell.x] + 0.5) / 16.0;
    let stepped = min(floor(glow * STEPS + dither) / STEPS, 1.25) * light.state.x;
    return vec4<f32>(min(light.ambient.rgb + WARM * stepped, vec3<f32>(1.0)), 1.0);
}
