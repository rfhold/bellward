use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, CompareFunction, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

pub(super) struct Backlight;

impl Plugin for Backlight {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "silhouette.wgsl");
        app.add_plugins(MaterialPlugin::<Silhouette>::default());
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone)]
pub(super) struct Silhouette {
    #[uniform(0)]
    pub color: LinearRgba,
}

impl Material for Silhouette {
    fn fragment_shader() -> ShaderRef {
        ShaderRef::Path(AssetPath::from(embedded_path!("silhouette.wgsl")).with_source("embedded"))
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }

    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        if let Some(depth) = &mut descriptor.depth_stencil {
            // Bevy reverses depth. Only draw fragments behind an opaque surface.
            depth.depth_compare = CompareFunction::Less;
            depth.depth_write_enabled = false;
        }
        Ok(())
    }
}
