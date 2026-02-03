
#import bevy_pbr::mesh_functions::{get_world_from_local, mesh_position_local_to_clip}


@group(#{MATERIAL_BIND_GROUP}) @binding(0) var atlas_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var atlas_sampler: sampler;

struct VertexInput {
    @builtin(instance_index) instance_index: u32,
    @location(0) position: vec3<f32>,
    @location(1) uv: vec2<f32>,       
    @location(2) texture_index: u32,    
};

struct VertexOutput {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) texture_index: u32,
};

@vertex
fn vertex_main(input: VertexInput) -> VertexOutput {
    var out: VertexOutput;
    out.clip = mesh_position_local_to_clip(
        get_world_from_local(input.instance_index),
        vec4<f32>(input.position, 1.0),
    );
    out.uv = input.uv;
    out.texture_index = input.texture_index;
    return out;

}

@fragment
fn fragment_main(in: VertexOutput) -> @location(0) vec4<f32> {
    let tex_size = textureDimensions(atlas_texture); // vec2<u32>
    let tiles_count = f32(tex_size.x) / f32(tex_size.y);

    let u = fract(in.uv.x) / tiles_count + (1.0 / tiles_count * f32(in.texture_index));
    let v = fract(in.uv.y);

    return textureSample(atlas_texture, atlas_sampler, vec2(u, v));
}
