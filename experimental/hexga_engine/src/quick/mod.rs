//! Ready-to-use camera controls. Call `update` once per drawn frame, then apply `camera()`.
use crate::prelude::*;
use crate::graphics::camera::CameraPerspective;

/// Shared keyboard and mouse bindings for camera navigation.
#[derive(Clone, Debug)]
pub struct CameraBindings {
    pub movement: Dpad<KeyActions>,
    pub vertical: AxisBinding<KeyActions>,
    pub drag: MouseButton,
    pub reset: KeyCode,
}
impl Default for CameraBindings {
    fn default() -> Self {
        let key = |k| KeyActions::new().with_primary(Some(k));
        Self {
            movement: Dpad { left: key(KeyCode::A), right: key(KeyCode::D), up: key(KeyCode::W), down: key(KeyCode::S) },
            vertical: AxisBinding { negative: key(KeyCode::Q), positive: key(KeyCode::E) },
            drag: MouseButton::Left,
            reset: KeyCode::R,
        }
    }
}
impl CameraBindings {
    fn movement(&self) -> Vec3 {
        let [x, z] = self.movement.axes_in(&Input);
        let y = self.vertical.value_in(&Input);
        let v = vec3(x as float, y as float, z as float);
        let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
        if length > 1.0 { v / length } else { v }
    }
    fn drag_delta(&self) -> Vec2 {
        if Input.is_mouse_inside() && Input.is_down(self.drag) && !Input.is_pressed(self.drag) {
            Input.mouse_delta()
        } else {
            Vec2::ZERO
        }
    }
}

/// Orthographic 2D camera: WASD pans, dragging pans, and the wheel zooms. R resets the view.
#[derive(Clone, Debug)]
pub struct CameraControl2D {
    pub camera: Camera,
    pub bindings: CameraBindings,
    pub center: Vec2,
    /// Visible half-height in world units.
    pub half_height: float,
    pub move_speed: float,
}
impl Default for CameraControl2D {
    fn default() -> Self {
        Self { camera: Camera::CAMERA_2D, bindings: CameraBindings::default(), center: Vec2::ZERO, half_height: 2.0, move_speed: 2.0 }
    }
}
impl CameraControl2D {
    pub fn update(&mut self, dt: Duration, viewport: Vec2) {
        if viewport.x <= 0.0 || viewport.y <= 0.0 { return; }
        if Input.is_pressed(self.bindings.reset) { self.center = Vec2::ZERO; self.half_height = 2.0; }
        let movement = self.bindings.movement();
        let drag = self.bindings.drag_delta();
        self.center += vec2(movement.x, movement.z) * self.move_speed * dt.secs();
        self.center += vec2(-drag.x, drag.y) * (2.0 * self.half_height / viewport.y);
        self.half_height = (self.half_height * (-Input.mouse_wheel().y * 0.1).exp()).clamp(0.01, 10000.0);
        let sx = viewport.y / (viewport.x * self.half_height);
        let sy = 1.0 / self.half_height;
        self.camera = Camera::CAMERA_2D.with_matrix(Mat4::from_col(vector4(
            vec4(sx, 0.0, 0.0, 0.0), vec4(0.0, sy, 0.0, 0.0),
            vec4(0.0, 0.0, 1.0, 0.0), vec4(-self.center.x * sx, -self.center.y * sy, 0.0, 1.0),
        )));
    }
}
impl GetMatrix<float, 4, 4> for CameraControl2D { fn matrix(&self) -> Mat4 { self.camera.matrix } }
impl GetCamera for CameraControl2D { fn have_depth(&self) -> bool { false } }

/// Perspective orbit camera: drag to orbit, wheel to zoom, WASD to move the target,
/// Q/E to move vertically, and R to reset. Angles and mouse sensitivity are in radians.
#[derive(Clone, Debug)]
pub struct CameraControl3D {
    pub camera: Camera3D,
    pub bindings: CameraBindings,
    pub yaw: float,
    pub pitch: float,
    pub distance: float,
    pub sensitivity: float,
    pub move_speed: float,
}
impl Default for CameraControl3D {
    fn default() -> Self {
        Self {
            camera: Camera3D {
                pos: vec3(3.0, 2.0, 4.0), target: Vec3::ZERO, up: Vec3::Y, viewport: None,
                perspective: CameraPerspective { aspect: 1.0, y_fov: 45.0.degree(), z_near: 0.05, z_far: 1000.0 },
            },
            bindings: CameraBindings::default(), yaw: 0.6, pitch: 0.35, distance: 5.0,
            sensitivity: 0.005, move_speed: 2.0,
        }
    }
}
impl CameraControl3D {
    pub fn update(&mut self, dt: Duration, viewport: Vec2) {
        if viewport.x <= 0.0 || viewport.y <= 0.0 { return; }
        if Input.is_pressed(self.bindings.reset) {
            self.camera.target = Vec3::ZERO; self.yaw = 0.6; self.pitch = 0.35; self.distance = 5.0;
        }
        let drag = self.bindings.drag_delta();
        self.yaw -= drag.x * self.sensitivity;
        self.pitch = (self.pitch + drag.y * self.sensitivity).clamp(-1.5, 1.5);
        self.distance = (self.distance * (-Input.mouse_wheel().y * 0.1).exp()).clamp(0.2, 200.0);
        let movement = self.bindings.movement();
        let right = vec3(self.yaw.cos(), 0.0, -self.yaw.sin());
        let forward = vec3(-self.yaw.sin(), 0.0, -self.yaw.cos());
        self.camera.target += (right * movement.x + Vec3::Y * movement.y + forward * movement.z) * self.move_speed * dt.secs();
        self.camera.pos = self.camera.target + vec3(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos()) * self.distance;
        self.camera.perspective.aspect = viewport.x / viewport.y;
    }
}
impl GetMatrix<float, 4, 4> for CameraControl3D { fn matrix(&self) -> Mat4 { self.camera.matrix() } }
impl GetCamera for CameraControl3D { fn have_depth(&self) -> bool { true } }
