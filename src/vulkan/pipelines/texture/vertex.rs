use glm::Vec2;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Vertex {
    pub position: glm::Vec2,
    pub texture_coordinate: glm::Vec2,
}

impl Vertex {
    pub fn new(position: Vec2, texture_coordinate: Vec2) -> Self {
        return Self {
            position,
            texture_coordinate,
        };
    }

    pub fn get_binding_descriptions() -> [ash::vk::VertexInputBindingDescription; 1] {
        let binding_description = ash::vk::VertexInputBindingDescription {
            binding: 0,
            stride: std::mem::size_of::<Vertex>() as u32,
            input_rate: ash::vk::VertexInputRate::VERTEX,
        };
        return [binding_description];
    }

    #[allow(unused)]
    pub fn get_attribute_descriptions() -> [ash::vk::VertexInputAttributeDescription; 2] {
        let mut offset = 0;
        let position_attribute_description = ash::vk::VertexInputAttributeDescription {
            binding: 0,
            location: 0,
            format: ash::vk::Format::R32G32_SFLOAT,
            offset,
        };
        offset += std::mem::size_of::<glm::Vec2>() as u32;

        let texture_coordinate_attribute_description = ash::vk::VertexInputAttributeDescription {
            binding: 0,
            location: 1,
            format: ash::vk::Format::R32G32_SFLOAT,
            offset,
        };
        offset += std::mem::size_of::<glm::Vec2>() as u32;

        return [
            position_attribute_description,
            texture_coordinate_attribute_description,
        ];
    }
}

pub fn vert(position: glm::Vec2, texture_coordinate: glm::Vec2) -> Vertex {
    return Vertex::new(position, texture_coordinate);
}

pub fn verts(positions: Vec<Vec2>, texture_coordinates: Vec<Vec2>) -> Vec<Vertex> {
    return std::iter::zip(positions, texture_coordinates)
        .map(|(position, texture_coordinate)| vert(position, texture_coordinate))
        .collect();
}
