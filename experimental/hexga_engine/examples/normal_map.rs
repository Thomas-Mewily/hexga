//! A rock lit by the mouse, with a normal map: two textures with their own uv, a shader, and a render target.
//!
//! The scene is drawn twice: on the window, and on a small [`RenderTarget`] shown in the corner.
//! Resize the window: the scene follows it in real time, without being stretched.
//!
//! Run with `cargo run -p hexga_engine --example normal_map`.
use hexga_engine::prelude::*;

const LIGHTING_WGSL: &str = "
fn fragment(in: Fragment) -> vec4<f32> {
    let light = param(0).xyz; // in pixels, z is the height above the rock
    let size = param(1).xy;   // of the scene, in pixels

    let albedo = sample_0(in.uv0).rgb;
    let normal = normalize(sample_1(in.uv1).xyz * 2.0 - 1.0);

    // uv2 covers the scene once. The y of the normals goes up, the one of the pixels goes down.
    let to_light = (light - vec3(in.uv2 * size, 0.0)) * vec3(1.0, -1.0, 1.0);
    let distance = length(to_light) / light.z;
    let direction = normalize(to_light);

    let diffuse = max(dot(normal, direction), 0.0);
    let halfway = normalize(direction + vec3(0.0, 0.0, 1.0));
    let specular = pow(max(dot(normal, halfway), 0.0), 40.0) * 0.4;
    let attenuation = 2.5 / (1.0 + 0.35 * distance * distance);

    let lit = albedo * (0.06 + diffuse * attenuation * param(2).rgb) + specular * attenuation * param(2).rgb;
    return vec4(lit, 1.0) * in.color;
}";

struct Scene {
    rock: Texture,
    normal_map: Texture,
    shader: Shader,
}

impl Scene {
    /// `size` and `light` are in pixels of the window, also when drawn on a smaller target.
    fn draw(&self, size: Vec2, light: Vec2) {
        // Each texture has its own uv: the rock is 800 pixels wide, the bumps 500, and the last one covers the scene once.
        let quad = DrawQuad::new(Rect2::NDC, Color::WHITE)
            .with_texture_at(0, &self.rock)
            .with_texture_at(1, &self.normal_map)
            .with_uv_at(0, Rect2::new(Vec2::ZERO, size / 800.))
            .with_uv_at(1, Rect2::new(Vec2::ZERO, size / 500.));

        let params = [gvec4(light.x, light.y, 120., 0.), gvec4(size.x, size.y, 0., 0.), gvec4(1., 0.85, 0.6, 0.), GVec4::ZERO];
        Draw.with_sampler(Sampler::LINEAR.with_address(SamplerAddress::Repeat), |pen| {
            pen.with_shader(self.shader.clone(), params, |pen| pen.quad(quad));
        });
    }
}

#[hexga_engine::main]
async fn main() {
    // On the web there is no disk: the assets are embedded in the binary (elsewhere, they are read from the disk)
    wasm_embbed_dir!("asset", "experimental/hexga_engine/asset");
    let scene = Scene {
        rock: Texture::load("experimental/hexga_engine/asset/rock").expect("failed to read the rock"),
        // A normal map holds directions, not colors: no sRGB conversion.
        normal_map: Texture::load("experimental/hexga_engine/asset/normal_map").expect("failed to read the normal map"),
        shader: Shader::wgsl(LIGHTING_WGSL).unwrap_or_else(|err| panic!("{err}")),
    };
    let minimap = RenderTarget::new(vec2i(128, 128));

    loop {
        AppLoop.next_frame().await;

        let size = CurrentWindow.size().to_float();
        let light = Input.mouse_pos(); //if Input.is_mouse_inside() { Input.mouse_pos() } else { size / 2. };

        scene.draw(size, light);
        Draw.with_render_target(minimap.clone(), |_| scene.draw(size, light));

        // 200 pixels wide whatever the size of the window, with big pixels.
        let pixel = vec2(2. / size.x, 2. / size.y);
        let corner = Rect2::new(vec2(1., -1.) + vec2(-220., 20.) * pixel, vec2(200., 200.) * pixel);
        let frame = Rect2::new(corner.pos - pixel * 3., corner.size + pixel * 6.);
        Draw.quad(DrawQuad::new(frame, Color::BLACK));
        Draw.with_sampler(Sampler::NEAREST, |pen| {
            pen.quad(DrawQuad::new(corner, Color::WHITE).with_texture(Texture::from(&minimap)));
        });
    }
}
