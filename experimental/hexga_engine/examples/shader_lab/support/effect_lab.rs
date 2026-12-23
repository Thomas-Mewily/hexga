//! Shared interactive controls for the shader examples. No assets or application-owned temporary textures are needed.
use hexga_engine::prelude::*;

const NAMES: [&str; 11] = ["Rainbow", "Stars", "Iridescence", "Glass / vibrancy", "Pixel coverage", "Shader clip", "Hollow field", "Waveforms", "Vignette", "Blur", "Reorder effects"];

fn slider(ui: &mut Draw, name: &str, value: &mut float, min: float, max: float) {
    ui.ui_id((name, "label"));
    ui.ui_text(ui_format!("{name}: {value:.2}"));
    ui.ui_id(name);
    let default_id = ui.ui_next_id().child_hint(UiID::hash_hint("default"));
    let default = ui.with_ui(|ui| *ui.memory.numbers.entry(default_id).or_insert(*value));
    ui.ui_slider_default(value, min..=max, default);
}

fn scene(rect: Rect2, time: float, transparent: bool) {
    if !transparent {
        rect.with_color(Color::rgb(0.025, 0.045, 0.085)).draw();
        for x in 0..12 {
            for y in 0..10 {
                if (x + y) % 2 == 0 {
                    Rect2::new(rect.pos + rect.size * vec2(x as float / 12., y as float / 10.), rect.size / vec2(12., 10.)).with_color(Color::rgb(0.09, 0.15, 0.23)).draw();
                }
            }
        }
    }
    for i in 0..7 {
        let angle = i as float / 7. + time * 0.025;
        let center = rect.center() + angle.turn().to_vec2(1.) * rect.size * 0.28;
        DrawCircle::new(center, rect.size.y * 0.055).with_color(hsla(i as float / 7., 0.8, 0.6, 1.).to_rgba()).draw();
    }
    Rect2::new_centered(rect.center(), rect.size * vec2(0.4, 0.13)).with_color(Color::rgb(0.85, 0.9, 1.)).draw();
    DrawText::new("HEXGA", rect.pos + rect.size * vec2(0.3, 0.54), rect.size.y * 0.08).with_color(Color::rgb(0.03, 0.08, 0.15)).draw();
}

pub async fn run(mut mode: usize) {
    Draw.ui_style_mut(|s| {
        let v = UiFloat::viewport_min;
        s.text.body = v(0.022);
        s.text.caption = v(0.018);
        s.text.title = v(0.032);
        s.margin = UiVec::splat(v(0.003));
        s.padding = v(0.008);
        s.button.size.y = v(0.045);
        s.button.padding = UiVec::splat(v(0.006));
        s.field.size.y = v(0.045);
        s.slider.size.y = v(0.028);
        s.slider.thumb = v(0.009);
        s.slider.track = v(0.005);
        s.toggle.size = v(0.025);
    });
    let mut field = ScalarField::<float> { radius: 0.65, falloff: if mode == 6 { -2. } else { 0. }, ..Default::default() };
    let mut wave = Waveform::<float>::default();
    let mut strength = 1.;
    let mut speed = 0.2;
    let mut direction = 0.6;
    let mut scale = 3.;
    let mut radial = 0.;
    let mut distortion = 0.2;
    let mut plastic = 0.6;
    let mut density = 0.3;
    let mut star_scale = 16.;
    let mut min_size = 1.;
    let mut max_size = 10.;
    let mut width = 0.12;
    let mut blur = 0.45;
    let mut refraction = 10.;
    let mut vibrancy = 0.7;
    let mut tint = Color::rgba(0.75, 0.88, 1., 0.2);
    let mut star_color = Color::WHITE;
    let mut coverage = 0.5;
    let mut cell_size = 2.;
    let mut clip = ShaderClip::<float> { strength: 1., amplitude: 0.08, ..Default::default() };
    let mut clipped = mode == 5;
    let mut paused = false;
    let mut bypass = false;
    let mut time = 0.;
    let mut last_time = 0.;
    let mut order = ["Rainbow", "Stars", "Iridescence", "Vignette"];
    let wave_shader = Shader::wgsl(r#"
fn fragment(in: Fragment) -> vec4<f32> {
    let value = waveform(in.uv0.x * 12.5663706, param(0));
    return vec4<f32>(vec3<f32>(0.12, 0.6, 0.9) * (value * 0.5 + 0.5), 1.0);
}"#).expect("waveform shader");
    loop {
        AppLoop.next_frame().await;
        let now = Time::since_launch().secs();
        if !paused { time += now - last_time; }
        last_time = now;
        CurrentWindow.set_title(format!("{} | shader controls", NAMES[mode]));
        let _focus = Draw.focus(Rect2::ASPECT_16_9);
        Draw.ui_root().with_color(Color::rgb(0.012, 0.018, 0.03)).draw();
        let ui = &mut Draw;
        let mut row = ui.ui_container(UiVec::ZERO, UiSeparatorAxis::X);
        let panel_width = row.rect().size.x * 0.3;
        {
            let mut panel = row.ui_panel(UiVec::new(UiFloat::value(panel_width), UiFloat::ZERO), UiSeparatorAxis::Y);
            panel.ui_title(NAMES[mode]);
            if panel.ui_button("Next effect").is_clicked() { mode = (mode + 1) % NAMES.len(); }
            panel.ui_checkbox(&mut bypass, "Bypass effects");
            panel.ui_checkbox(&mut paused, "Pause scene");
            let mut ui = panel.ui_scroll_area(UiVec::ZERO);
            slider(&mut ui, "Intensity", &mut strength, 0., 2.);
            slider(&mut ui, "Speed", &mut speed, -2., 2.);
            match mode {
                0 | 6 => {
                    slider(&mut ui, "Direction", &mut direction, -3.14159, 3.14159);
                    slider(&mut ui, "Color bands", &mut scale, 0.2, 12.);
                    slider(&mut ui, "Directional / radial", &mut radial, 0., 1.);
                    slider(&mut ui, "Distortion", &mut distortion, 0., 2.);
                    slider(&mut ui, "Plastic gloss", &mut plastic, 0., 1.);
                }
                1 => {
                    slider(&mut ui, "Star density", &mut density, 0., 1.);
                    slider(&mut ui, "Star plane scale", &mut star_scale, 2., 40.);
                    slider(&mut ui, "Minimum size", &mut min_size, 0.5, 15.);
                    slider(&mut ui, "Maximum size", &mut max_size, 1., 30.);
                    ui.ui_color(&mut star_color);
                }
                2 => {
                    slider(&mut ui, "Direction", &mut direction, -3.14159, 3.14159);
                    slider(&mut ui, "Reflection width", &mut width, 0.01, 0.6);
                    slider(&mut ui, "Directional / radial", &mut radial, 0., 1.);
                    ui.ui_color(&mut star_color);
                }
                3 => {
                    slider(&mut ui, "Blur", &mut blur, 0., 1.);
                    slider(&mut ui, "Refraction", &mut refraction, -40., 40.);
                    slider(&mut ui, "Vibrancy", &mut vibrancy, -1., 3.);
                    ui.ui_color(&mut tint);
                }
                4 => {
                    slider(&mut ui, "Pixel coverage", &mut coverage, 0., 1.);
                    slider(&mut ui, "Dither cell size", &mut cell_size, 1., 8.);
                }
                9 => { slider(&mut ui, "Blur radius", &mut blur, 0., 1.); }
                10 => {
                    ui.ui_text("Drag rows to change effect order");
                    let items = order.iter().map(|name| UiButton::new(UiText::new(*name)));
                    let list = ui.ui_add(UiList::new(items).with_size(UiVec::new(UiFloat::ZERO, UiFloat::viewport_min(0.25))).with_draggable(true));
                    if let Some((a, b)) = list.value.swap { order.swap(a, b); }
                }
                _ => {}
            }
            ui.ui_separator();
            ui.ui_text("Shared spatial influence");
            slider(&mut ui, "Center X", &mut field.center.x, 0., 1.);
            slider(&mut ui, "Center Y", &mut field.center.y, 0., 1.);
            slider(&mut ui, "Radius", &mut field.radius, 0.01, 1.5);
            slider(&mut ui, "Dead zone", &mut field.dead_zone, 0., 0.5);
            slider(&mut ui, "Falloff (negative = hollow)", &mut field.falloff, -4., 4.);
            slider(&mut ui, "Radial / square", &mut field.shape_mix, 0., 1.);
            ui.ui_separator();
            ui.ui_text("Wave: sine / triangle / saw / square");
            slider(&mut ui, "Wave shape", &mut wave.shape, 0., 3.);
            slider(&mut ui, "Wave exponent", &mut wave.exponent, 0., 8.);
            slider(&mut ui, "Absolute wave", &mut wave.absolute, 0., 1.);
            slider(&mut ui, "Phase", &mut wave.phase, -3.14159, 3.14159);
            ui.ui_checkbox(&mut clipped, "Apply shader clip");
            if clipped || mode == 5 || mode == 8 {
                slider(&mut ui, "Clip circle / rectangle", &mut clip.shape_mix, 0., 1.);
                slider(&mut ui, "Corner roundness", &mut clip.roundness, 0., 1.);
                slider(&mut ui, "Clip feather", &mut clip.feather, 0., 0.3);
                slider(&mut ui, "Hollow / reverse", &mut clip.hollow, 0., 1.);
                slider(&mut ui, "Boundary amplitude", &mut clip.amplitude, 0., 0.5);
                slider(&mut ui, "Boundary waves", &mut clip.frequency, 0., 16.);
            }
        }
        let preview = row.ui_alloc(UiVec::ZERO).rect;
        drop(row);
        // A visible background makes the coverage and clip masks easy to inspect.
        preview.with_color(Color::rgb(0.2, 0.12, 0.16)).draw();
        let rainbow = Rainbow { strength, direction, scale, speed, radial, distortion, plastic, field, wave };
        let stars = Stars { strength, count: density * star_scale * star_scale, scale: star_scale, min_size, max_size, speed: speed * 10., color: star_color, field, wave };
        let reflection = Iridescence { strength, direction, width, speed, color: star_color, radial, field, wave };
        let vignette = Vignette { center: field.center, radius: Vec2::splat(field.radius), strength, hollow: clip.hollow,
            shape_mix: field.shape_mix, exponent: wave.exponent, wave_shape: wave.shape, wave_absolute: wave.absolute,
            wave_amplitude: clip.amplitude, wave_count: clip.frequency, wave_offset: wave.phase + time * speed,
            amplitude_variation: 0., ..Default::default() };
        Draw.with_effects(preview, |effects| {
            if !bypass {
                match mode {
                    0 | 6 => effects.push(rainbow),
                    1 => effects.push(stars),
                    2 => effects.push(reflection),
                    3 => effects.push(Glass { strength, blur: blur * 24., refraction, vibrancy, tint, field }),
                    4 => effects.push(CoverageDither { coverage, size: cell_size, field }),
                    7 => effects.push(ShaderState { shader: Some(wave_shader.clone_handle()), params: [waveform_params(wave), GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO, GVec4::ZERO] }),
                    8 => effects.push(vignette),
                    9 => effects.push(Blur::new(blur)),
                    10 => {
                        for effect in order {
                            match effect {
                                "Rainbow" => effects.push(rainbow),
                                "Stars" => effects.push(stars),
                                "Iridescence" => effects.push(reflection),
                                _ => effects.push(vignette),
                            }
                        }
                    }
                    _ => {}
                }
                if clipped || mode == 5 {
                    effects.push(ShaderClip { center: field.center, wave, speed, ..clip });
                }
            }
        }, |_| scene(preview, time, false));
        if mode == 7 {
            let points: Vec<Vec2> = (0..256).map(|i| {
                let x = i as float / 255.;
                preview.pos + preview.size * vec2(x, 0.5 + wave.sample(x * (std::f64::consts::TAU as float) * 2.) * 0.4)
            }).collect();
            let _line = Draw.scope_thickness(preview.size.y * 0.004);
            for pair in points.windows(2) { Segment2::new(pair[0], pair[1]).with_color(Color::WHITE).draw(); }
        }
    }
}
