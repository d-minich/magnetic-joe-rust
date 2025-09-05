#version 450
layout(binding = 0) uniform sampler2D mtsdf;

layout(location = 0) in vec2 mtsdfCoord;
layout(location = 1) in vec3 textColor;

layout(location = 0) out vec4 outColor;

const float textWidth = 0.5;
const float textEdge = 0.1;

const float shadowWidth = 0.5;
const float shadowEdge = 0.1;
const vec3 shadowColor = vec3(0.0, 0.0, 0.0);
const vec2 shadowOffset = vec2(-0.007, -0.003);

void main() {
    // We won't use MSDF approach here - only SDF for now
    float textDist = 1.0 - texture(mtsdf, mtsdfCoord).a;
    float textAlpha = 1.0 - smoothstep(textWidth, textWidth + textEdge, textDist);

    float shadowDist = 1.0 - texture(mtsdf, mtsdfCoord + shadowOffset).a;
    float shadowAlpha = 1.0 - smoothstep(shadowWidth, shadowWidth + shadowEdge, shadowDist);

    float overallAlpha = textAlpha + (1.0 - textAlpha) * shadowAlpha;
    vec3 overallColor = mix(shadowColor, textColor, textAlpha / overallAlpha);

    outColor = vec4(overallColor, overallAlpha);
}
