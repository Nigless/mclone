use bevy::{
    app::{App, FixedFirst, Plugin},
    asset::{Asset, Assets, Handle},
    ecs::{
        resource::Resource,
        system::{Commands, If, Res, ResMut},
    },
    image::{Image, ImageSampler, ImageSamplerDescriptor, TextureAtlasBuilder},
    math::UVec2,
    mesh::{Mesh, MeshVertexAttribute, MeshVertexBufferLayoutRef, VertexFormat},
    pbr::{Material, MaterialPipeline, MaterialPipelineKey, MaterialPlugin},
    reflect::TypePath,
    render::{
        alpha::AlphaMode,
        render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    },
    shader::ShaderRef,
};

use crate::asset_collection::{
    AssetBuilder, AssetCollection, AssetRef, AssetResolver, InsertAsset,
};

pub const ATLAS_TILES: usize = 16;

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct ChunkMaterial {
    #[texture(0)]
    #[sampler(1)]
    atlas: Handle<Image>,
}

impl ChunkMaterial {
    pub const ATTRIBUTE_TEXTURE_INDEX: MeshVertexAttribute =
        MeshVertexAttribute::new("Texture_Index", 106267351, VertexFormat::Uint32);
}

impl Material for ChunkMaterial {
    fn fragment_shader() -> ShaderRef {
        "chunk.wgsl".into()
    }

    fn vertex_shader() -> ShaderRef {
        "chunk.wgsl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Opaque
    }

    fn specialize(
        _pipeline: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        layout: &MeshVertexBufferLayoutRef,
        _key: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        let vertex_layout = layout.0.get_layout(&[
            Mesh::ATTRIBUTE_POSITION.at_shader_location(0),
            Mesh::ATTRIBUTE_UV_0.at_shader_location(1),
            Self::ATTRIBUTE_TEXTURE_INDEX.at_shader_location(2),
        ])?;
        descriptor.vertex.buffers = vec![vertex_layout];
        Ok(())
    }
}

struct ChunkAtlasAsset;

impl AssetRef for ChunkAtlasAsset {
    type Asset = Image;
}

pub struct ChunkMaterialAsset;

impl AssetRef for ChunkMaterialAsset {
    type Asset = ChunkMaterial;
}

impl AssetBuilder for ChunkMaterialAsset {
    fn build(mut rsv: AssetResolver) -> Self::Asset {
        ChunkMaterial {
            atlas: rsv.get_lazy::<ChunkAtlasAsset>(),
        }
    }
}

#[derive(Resource, Default)]
pub struct TextureMap {
    data: Vec<Handle<Image>>,
}

impl TextureMap {
    pub fn len(&self) -> usize {
        self.data.len()
    }

    pub fn push(&mut self, value: Handle<Image>) {
        self.data.push(value);
    }
}

pub struct TextureMapPlugin;

impl Plugin for TextureMapPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(MaterialPlugin::<ChunkMaterial>::default())
            .insert_asset::<ChunkMaterialAsset>()
            .insert_resource(TextureMap::default())
            .add_systems(FixedFirst, resolve_atlas);
    }
}

fn resolve_atlas(
    mut commands: Commands,
    texture_map: If<Res<TextureMap>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<ChunkMaterial>>,
    images_collection: Res<AssetCollection<Image>>,
    materials_collection: Res<AssetCollection<ChunkMaterial>>,
) {
    let Some(refs): Option<Vec<_>> = texture_map
        .data
        .iter()
        .map(|h| Some((h, images.get(h)?)))
        .collect()
    else {
        return;
    };

    let mut atlas_builder = TextureAtlasBuilder::default();

    for (handle, img) in refs {
        atlas_builder.initial_size(UVec2 {
            y: img.size().y,
            x: img.size().y * ATLAS_TILES as u32,
        });
        atlas_builder.max_size(UVec2 {
            y: img.size().y,
            x: img.size().y * ATLAS_TILES as u32,
        });

        atlas_builder.add_texture(Some(handle.into()), img);
    }

    let (_, _, mut atlas) = atlas_builder.build().unwrap();

    atlas.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::nearest());

    images
        .insert(&images_collection.get::<ChunkAtlasAsset>(), atlas)
        .unwrap();

    commands.remove_resource::<TextureMap>();

    materials.get_mut(&materials_collection.get::<ChunkMaterialAsset>()); // force update
}
