#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct PushConstants {
    pub model: glm::Mat4,
    pub color: glm::Vec3,
}

impl PushConstants {
    pub fn size() -> usize {
        return std::mem::size_of::<Self>();
    }

    pub fn as_bytes(&self) -> &[u8] {
        return unsafe {
            std::slice::from_raw_parts((self as *const Self) as *const u8, Self::size())
        };
    }
}

pub fn pushc(model: glm::Mat4, color: glm::Vec3) -> PushConstants {
    return PushConstants { model, color };
}
