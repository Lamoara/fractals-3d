use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Copy, Clone, Pod, Zeroable, Default)]
pub struct ResolutionUniform {
    pub resolution: [f32; 2],
    pub _padding: [f32; 2], // 16-byte alignment
}

impl ResolutionUniform {
    pub fn new (x: f32, y: f32) -> Self {
        Self { resolution: [x, y], ..Default::default() }
    }
}
