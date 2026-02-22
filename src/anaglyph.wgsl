#import bevy_sprite::mesh2d_vertex_output::VertexOutput

@group(2) @binding(0) var left_texture: texture_2d<f32>;
@group(2) @binding(1) var left_sampler: sampler;
@group(2) @binding(2) var right_texture: texture_2d<f32>;
@group(2) @binding(3) var right_sampler: sampler;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let left_color = textureSample(left_texture, left_sampler, in.uv).rgb;
    let right_color = textureSample(right_texture, right_sampler, in.uv).rgb;

    // Dubois 算法矩阵 (红-青)
    let m_l = mat3x3<f32>(
        0.456, 0.500, 0.176,
        -0.040, -0.038, -0.016,
        -0.015, -0.021, -0.005
    );
    let m_r = mat3x3<f32>(
        -0.043, -0.088, -0.002,
        0.378, 0.734, -0.018,
        -0.072, -0.113, 1.226
    );

    let color = (transpose(m_l) * left_color) + (transpose(m_r) * right_color);
    return vec4<f32>(color, 1.0);
}
