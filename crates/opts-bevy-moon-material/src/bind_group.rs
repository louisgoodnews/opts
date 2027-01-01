//! The `AsBindGroup` of [`MoonMaterial`](crate::MoonMaterial), written by hand (OPTS-127 stage 1).
//!
//! It is what `#[derive(AsBindGroup)]` generated for the same fields, so the layout and the bind
//! group are unchanged: binding 0 the `params` uniform (visible to the vertex and fragment stages,
//! as the derive emitted), binding 1 the photograph (`texture_2d<f32>`, filterable float, D2),
//! binding 2 its filtering sampler. Without a photograph the fallback image of the dimension is
//! bound. Non-bindless, and no bind group data. The derive path does not compile in this crate: it
//! resolves `bevy` through the manifest, which does not name it.

use opts_bevy_core::bevy::ecs::system::lifetimeless::SRes;
use opts_bevy_core::bevy::ecs::system::SystemParamItem;
use opts_bevy_core::bevy::prelude::Vec4;
use opts_bevy_core::bevy::render::render_asset::RenderAssets;
use opts_bevy_core::bevy::render::render_resource::{
    encase, AsBindGroup, AsBindGroupError, BindGroupBuilder, BindGroupLayout, BindGroupLayoutEntry,
    BindingType, BufferBindingType, BufferInitDescriptor, BufferUsages, SamplerBindingType,
    ShaderStages, ShaderType, TextureSampleType, TextureViewDimension, UnpreparedBindingResource,
};
use opts_bevy_core::bevy::render::renderer::RenderDevice;
use opts_bevy_core::bevy::render::texture::{FallbackImage, GpuImage};

use crate::MoonMaterial;

/// The sample type the photograph's sampler needs (the derive's default `sample_type`).
const FILTERABLE_FLOAT: TextureSampleType = TextureSampleType::Float { filterable: true };

impl AsBindGroup for MoonMaterial {
    type Data = ();
    type Param = (SRes<RenderAssets<GpuImage>>, SRes<FallbackImage>);

    fn label() -> &'static str {
        "MoonMaterial"
    }

    fn bind_group_data(&self) -> Self::Data {}

    fn build_bind_group(
        &self,
        _layout: &BindGroupLayout,
        render_device: &RenderDevice,
        (images, fallback): &mut SystemParamItem<'_, '_, Self::Param>,
        _force_no_bindless: bool,
        output: &mut BindGroupBuilder,
    ) -> Result<(), AsBindGroupError> {
        let mut buffer = encase::UniformBuffer::new(Vec::new());
        buffer.write(&self.params).unwrap();
        let uniform = render_device.create_buffer_with_data(&BufferInitDescriptor {
            label: None,
            usage: BufferUsages::UNIFORM,
            contents: buffer.as_ref(),
        });

        // The fallible photograph entries first, so that a photograph not yet loaded returns
        // before anything is allocated for the bind group.
        let (view, sampler) = match &self.texture {
            Some(handle) => {
                let image = images
                    .get(handle)
                    .ok_or(AsBindGroupError::RetryNextUpdate)?;
                let Some(sample_type) = image
                    .texture_descriptor
                    .format
                    .sample_type(None, Some(render_device.features()))
                else {
                    return Err(AsBindGroupError::InvalidSamplerType(
                        2,
                        "None".to_string(),
                        format!("{:?}", [FILTERABLE_FLOAT]),
                    ));
                };
                if sample_type != FILTERABLE_FLOAT {
                    return Err(AsBindGroupError::InvalidSamplerType(
                        2,
                        format!("{sample_type:?}"),
                        format!("{:?}", [FILTERABLE_FLOAT]),
                    ));
                }
                (image.texture_view.clone(), image.sampler.clone())
            }
            None => (
                fallback.d2.texture_view.clone(),
                fallback.d2.sampler.clone(),
            ),
        };

        output
            .binding_resources
            .push((0, UnpreparedBindingResource::Buffer(uniform)));
        output.binding_resources.push((
            1,
            UnpreparedBindingResource::TextureView(TextureViewDimension::D2, view),
        ));
        output.binding_resources.push((
            2,
            UnpreparedBindingResource::Sampler(SamplerBindingType::Filtering, sampler),
        ));
        Ok(())
    }

    fn bind_group_layout_entries(
        _render_device: &RenderDevice,
        _force_no_bindless: bool,
    ) -> Vec<BindGroupLayoutEntry>
    where
        Self: Sized,
    {
        let fragment_vertex = ShaderStages::VERTEX | ShaderStages::FRAGMENT;
        vec![
            BindGroupLayoutEntry {
                binding: 0,
                visibility: fragment_vertex | ShaderStages::COMPUTE,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: Some(<Vec4 as ShaderType>::min_size()),
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: fragment_vertex,
                ty: BindingType::Texture {
                    multisampled: false,
                    sample_type: FILTERABLE_FLOAT,
                    view_dimension: TextureViewDimension::D2,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 2,
                visibility: fragment_vertex,
                ty: BindingType::Sampler(SamplerBindingType::Filtering),
                count: None,
            },
        ]
    }
}
