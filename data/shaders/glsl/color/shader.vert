#version 450
layout(location = 0) in vec2 inPosition;
layout(location = 1) in vec3 inColor;

layout ( push_constant ) uniform PushConstants {
    mat4 model;
} pushConstants;

layout(location = 0) out vec3 color;

void main() {
    gl_Position = pushConstants.model * vec4(inPosition, 0.0, 1.0);
    color = inColor;
}
