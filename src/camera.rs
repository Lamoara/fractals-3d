use glam::{vec3, Mat3, Vec3};

#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable, Default, Debug)]
pub struct CameraUniform {
    pub position: Vec3,
    pub _pad0: f32,
    pub rotation: Vec3,
    pub _pad1: f32,
    pub fov: f32,
    pub _pad2: [f32; 3],
}

impl CameraUniform {
    pub fn new(position: Vec3, fov: f32) -> Self {
        Self {
            position,
            rotation: vec3(0.0, 0.0, -1.0),
            fov,
            ..Default::default()
        }
    }

    pub fn rotate_x(&mut self, degrees: f32) {
        let degrees = degrees.to_radians();
        self.rotation = Mat3::from_rotation_x(degrees) * self.rotation;
    }

    pub fn rotate_y(&mut self, degrees: f32) {
        let degrees = degrees.to_radians();
        self.rotation = Mat3::from_rotation_y(degrees) * self.rotation;
    }

    pub fn rotate_z(&mut self, degrees: f32) {
        let degrees = degrees.to_radians();
        self.rotation = Mat3::from_rotation_z(degrees) * self.rotation;
    }

    pub fn move_forward(&mut self, distance: f32) {
        self.position += self.forward() * distance;
    }

    pub fn move_up(&mut self, distance: f32) {
        self.position += self.up() * distance;
    }

    pub fn move_right(&mut self, distance: f32) {
        self.position += self.right() * distance;
    }

    pub fn forward(&self) -> Vec3 {
        self.rotation.normalize()
    }

    pub fn up(&self) -> Vec3 {
        let right = self.forward().cross(glam::Vec3::Y).normalize();
        self.forward().cross(right).normalize()
    }

    pub fn right(&self) -> Vec3 {
        self.forward().cross(Vec3::Y).normalize()
    }

    pub fn set_direction_from_angles(&mut self, yaw: f32, pitch: f32) {
        self.rotation = vec3(
            yaw.cos() * pitch.cos(),
            pitch.sin(),
            yaw.sin() * pitch.cos(),
        )
        .normalize();
    }
}
