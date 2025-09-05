#version 450
layout(location = 0) in vec2 inPosition;
layout(location = 1) in vec2 inMTSDFCoord;

layout ( push_constant ) uniform PushConstants {
    mat4 model;
    vec3 textColor;
} pushConstants;

layout(location = 0) out vec2 mtsdfCoord;
layout(location = 1) out vec3 textColor;

void main() {
    gl_Position = pushConstants.model * vec4(inPosition, 0.0, 1.0);
    textColor = pushConstants.textColor;
    mtsdfCoord = inMTSDFCoord;
}
