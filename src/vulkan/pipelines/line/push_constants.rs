#[repr(C)]
pub struct PushConstants {
    pub model: glm::Mat4,
}

impl PushConstants {
    pub fn size() -> usize {
        return std::mem::size_of::<Self>();
    }

    pub fn _as_bytes(&self) -> &[u8] {
        return unsafe {
            std::slice::from_raw_parts((self as *const Self) as *const u8, Self::size())
        };
    }
}

pub fn _pushc(model: glm::Mat4) -> PushConstants {
    return PushConstants { model };
}
