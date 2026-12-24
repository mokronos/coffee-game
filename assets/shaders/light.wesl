// Multiplies the light of the sky, the sun and the lamps onto the finished picture.
//
// Places are east, south and up in map pixels. A pixel at the height h stands on the ground h further south than it is seen.

struct Shine {
    sky: vec4<f32>,
    // colour, strength of the northern lights
    sun: vec4<f32>,
    // towards the sun for every pixel upwards, strength of the lamps, time
    slant: vec4<f32>,
    // left, top, width, height
    sight: vec4<f32>,
    ground: vec4<f32>,
    // east, south, radius, height
    lamps: array<vec4<f32>, 32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> shine: Shine;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var relief: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var shadows: texture_2d<f32>;

const WARM = vec3<f32>(1.0, 0.56, 0.2);
const FINE = 2.0;
const HALF = 0.7071;
const STEPS = 18;

// What is seen at a place on the map: right, up, height.
fn look(at: vec2<f32>) -> vec3<f32> {
    let texel = textureLoad(relief, vec2<i32>((at - shine.sight.xy) * FINE), 0);
    return vec3<f32>((texel.rg * 255.0 - 128.0) / 127.0, texel.b * 255.0);
}

// How high the shadow reaches above a place on the ground.
fn cover(at: vec2<f32>) -> f32 {
    return textureLoad(shadows, vec2<i32>((at - shine.ground.xy) * FINE), 0).b * 255.0;
}

fn sunlit(stand: vec3<f32>) -> f32 {
    let foot = stand.xy - shine.slant.xy * stand.z;
    let gap = cover(foot) - stand.z;
    let soft = clamp(gap * 0.035, 0.5, 2.5);
    var open = 0.0;
    for (var i = 0; i < 5; i++) {
        let side = vec2<f32>(f32(i % 3 - 1), f32(i / 3 * 2 - 1) * select(1.0, 0.0, i == 4)) * soft;
        open += select(0.0, 0.2, cover(foot + side) < stand.z + 5.0);
    }
    return open;
}

// Curtains of green and violet that wander over the valley.
fn aurora(at: vec2<f32>, time: f32) -> vec3<f32> {
    let p = at / 150.0;
    let wave = 0.5 + 0.5 * sin(p.x * 1.3 + 1.7 * sin(p.y * 0.9 + time * 0.13) + time * 0.21);
    let folds = 0.72 + 0.28 * sin(p.x * 9.0 + 3.0 * sin(p.y * 0.7 + time * 0.23));
    let hue = 0.5 + 0.5 * sin(p.x * 0.7 - p.y * 0.8 + time * 0.09);
    return mix(vec3<f32>(0.12, 0.8, 0.46), vec3<f32>(0.55, 0.28, 0.95), hue) * wave * wave * wave * folds;
}

fn hidden(stand: vec3<f32>, lamp: vec3<f32>, shift: f32) -> f32 {
    let way = lamp - stand;
    for (var i = 0; i < STEPS; i++) {
        let on = stand + way * (f32(i) + shift) / f32(STEPS);
        let there = look(vec2<f32>(on.x, on.y - on.z));
        let foot = on.y - on.z + there.z;
        let own = abs(foot - stand.y) < 3.0;
        let post = abs(foot - lamp.y) < 4.0 && abs(on.x - lamp.x) < 12.0;
        if there.z > 2.0 && abs(there.z - on.z) < 5.0 && !own && !post {
            return 0.0;
        }
    }
    return 1.0;
}

@fragment
fn fragment(@location(0) world_position: vec4<f32>) -> @location(0) vec4<f32> {
    let at = (floor(vec2<f32>(world_position.x, -world_position.y) * FINE) + 0.5) / FINE;
    let seen = look(at);
    let faces = vec3<f32>(seen.xy, sqrt(max(0.0, 1.0 - dot(seen.xy, seen.xy))));
    let stand = vec3<f32>(at.x, at.y + seen.z, seen.z);

    let sun = normalize(vec3<f32>(shine.slant.x, (1.0 - shine.slant.y) * HALF, (1.0 + shine.slant.y) * HALF));
    let straight = max(dot(faces, sun), 0.0);
    var light = shine.sky.rgb * (0.86 + 0.2 * faces.y);
    if straight > 0.0 {
        light += shine.sun.rgb * straight * sunlit(stand);
    }

    if shine.sun.w > 0.0 {
        light += 0.8 * shine.sun.w * aurora(at, shine.slant.w);
    }
    if shine.slant.z > 0.0 {
        let shift = fract(dot(floor(at * FINE), vec2<f32>(0.7549, 0.5698)));
        for (var i = 0; i < 32; i++) {
            let lamp = shine.lamps[i];
            if lamp.z <= 0.0 { break; }
            let way = vec3<f32>(lamp.xy, lamp.w) - stand;
            let far = length(way * vec3<f32>(1.0, 1.0, 0.5)) / (lamp.z * (1.0 + 0.03 * sin(shine.slant.w * 2.3 + lamp.x)));
            if far < 1.0 {
                let to = normalize(vec3<f32>(way.x, (way.z - way.y) * HALF, (way.z + way.y) * HALF));
                let fall = (1.0 - far) * (1.0 - far);
                let turned = 0.2 + 1.3 * max(dot(faces, to), 0.0);
                light += WARM * 2.4 * fall * turned * shine.slant.z * hidden(stand, vec3<f32>(lamp.xy, lamp.w), shift);
            }
        }
    }
    return vec4<f32>(min(light, vec3<f32>(2.0)) * 0.5, 1.0);
}
