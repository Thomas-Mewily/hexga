//! Ready-to-use camera controls. Call `update` once per drawn frame, then apply `camera()`.
use crate::prelude::*;
use crate::graphics::camera::CameraPerspective;

/// Shared keyboard and mouse bindings for camera navigation. The fingers of a touch screen don't need one (see [`Gestures`]).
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
        let horizontal = self.movement.direction_float(Input);
        let vertical = self.vertical.value_in(&Input) as float;
        vec3(horizontal.x, vertical, horizontal.y).normalized()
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
///
/// On a touch screen, a finger pans, and two fingers zoom and rotate: what is under them stays under them.
#[derive(Clone, Debug)]
pub struct CameraControl2D {
    pub camera: Camera,
    pub bindings: CameraBindings,
    pub center: Vec2,
    /// Visible half-height in world units.
    pub half_height: float,
    /// How much the camera is turned: what it sees turns the other way.
    pub rotation: Angle,
    /// Two fingers rotate it.
    pub can_rotate: bool,
    pub move_speed: float,
}
impl Default for CameraControl2D {
    fn default() -> Self {
        Self { camera: Camera::CAMERA_2D, bindings: CameraBindings::default(), center: Vec2::ZERO, half_height: 2.0, rotation: Angle::ZERO, can_rotate: true, move_speed: 2.0 }
    }
}
impl CameraControl2D {
    /// From the screen to the world: turned as the camera.
    fn rotated(&self, vector: Vec2) -> Vec2 {
        let (cos, sin) = self.rotation.cos_sin();
        vec2(vector.x * cos - vector.y * sin, vector.x * sin + vector.y * cos)
    }
    /// The fingers: what is under them stays under them.
    fn gestures(&mut self, viewport: Vec2) {
        let gestures = Input.gestures();
        // From the center of the screen, in the world without its rotation.
        let from_center = |pixel: Vec2, half_height: float| vec2(pixel.x - viewport.x / 2.0, viewport.y / 2.0 - pixel.y) * (2.0 * half_height / viewport.y);
        let under = self.center + self.rotated(from_center(gestures.pos - gestures.scroll, self.half_height));
        self.half_height = (self.half_height / gestures.zoom.y).clamp(0.01, 10000.0);
        if self.can_rotate {
            self.rotation -= gestures.rotate;
        }
        self.center = under - self.rotated(from_center(gestures.pos, self.half_height));
    }

    pub fn update(&mut self, dt: Duration, viewport: Vec2) {
        if viewport.x <= 0.0 || viewport.y <= 0.0 { return; }
        if Input.is_pressed(self.bindings.reset) { self.center = Vec2::ZERO; self.half_height = 2.0; self.rotation = Angle::ZERO; }
        let movement = self.bindings.movement();
        let drag = self.bindings.drag_delta();
        self.center += self.rotated(vec2(movement.x, movement.z)) * self.move_speed * dt.secs();
        self.center += self.rotated(vec2(-drag.x, drag.y)) * (2.0 * self.half_height / viewport.y);
        self.gestures(viewport);
        self.half_height = (self.half_height * (-Input.mouse_wheel().y * 0.1).exp()).clamp(0.01, 10000.0);
        let sx = viewport.y / (viewport.x * self.half_height);
        let sy = 1.0 / self.half_height;
        let (cos, sin) = self.rotation.cos_sin();
        let center = vec2(self.center.x * cos + self.center.y * sin, self.center.y * cos - self.center.x * sin);
        self.camera = Camera::CAMERA_2D.with_matrix(Mat4::from_col(vector4(
            vec4(cos * sx, -sin * sy, 0.0, 0.0), vec4(sin * sx, cos * sy, 0.0, 0.0),
            vec4(0.0, 0.0, 1.0, 0.0), vec4(-center.x * sx, -center.y * sy, 0.0, 1.0),
        )));
    }
}
impl GetMatrix<float, 4, 4> for CameraControl2D { fn matrix(&self) -> Mat4 { self.camera.matrix } }
impl GetCamera for CameraControl2D { fn have_depth(&self) -> bool { false } }

/// Perspective orbit camera: drag to orbit, wheel to zoom, WASD to move the target,
/// Q/E to move vertically, and R to reset. Angles and mouse sensitivity are in radians.
///
/// On a touch screen, a finger orbits; two fingers move the target, zoom, and turn around it.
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
        let gestures = Input.gestures();
        let (orbit, pan) = if gestures.fingers >= 2 { (Vec2::ZERO, gestures.scroll) } else { (gestures.scroll, Vec2::ZERO) };
        self.yaw -= orbit.x * self.sensitivity + gestures.rotate.radian();
        self.pitch = (self.pitch + orbit.y * self.sensitivity).clamp(-1.5, 1.5);
        self.distance = (self.distance / gestures.zoom.y).clamp(0.2, 200.0);
        let movement = self.bindings.movement();
        let right = vec3(self.yaw.cos(), 0.0, -self.yaw.sin());
        let forward = vec3(-self.yaw.sin(), 0.0, -self.yaw.cos());
        self.camera.target += (right * movement.x + Vec3::Y * movement.y + forward * movement.z) * self.move_speed * dt.secs();
        // In the plane of the screen, at the distance of the target.
        let up = vec3(-self.yaw.sin() * self.pitch.sin(), self.pitch.cos(), -self.yaw.cos() * self.pitch.sin());
        let unit = 2.0 * self.distance * (self.camera.perspective.y_fov.radian() / 2.0).tan() / viewport.y;
        self.camera.target += (up * pan.y - right * pan.x) * unit;
        self.camera.pos = self.camera.target + vec3(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos()) * self.distance;
        self.camera.perspective.aspect = viewport.x / viewport.y;
    }
}
impl GetMatrix<float, 4, 4> for CameraControl3D { fn matrix(&self) -> Mat4 { self.camera.matrix() } }
impl GetCamera for CameraControl3D { fn have_depth(&self) -> bool { true } }
