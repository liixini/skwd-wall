use crate::contracts::rendering::{Develop, Frame, Shutter};

use super::geometry::QUAD_VERTICES;
use super::model::ScenePipeline;

const LABEL: &str = "skwd picker portrait";

fn byte_order(format: wgpu::TextureFormat) -> Option<bool> {
    match format.remove_srgb_suffix() {
        wgpu::TextureFormat::Bgra8Unorm => Some(true),
        wgpu::TextureFormat::Rgba8Unorm => Some(false),
        _ => None,
    }
}

impl ScenePipeline {
    pub(super) fn shoot(&self, device: &wgpu::Device, queue: &wgpu::Queue, shutter: &Shutter) {
        let Some(cards) = self.card_program() else { return };
        let Some(develop) = shutter.release() else { return };
        let [_, _, width, height] = self.view;
        let Some(bgra) = byte_order(self.format) else {
            log::warn!("scene: no picker picture from {:?}", self.format);
            develop(None);
            return;
        };
        let extent = wgpu::Extent3d {
            width: (width as u32).max(1),
            height: (height as u32).max(1),
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(LABEL),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: self.format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let texel = self.format.block_copy_size(None).unwrap_or_default();
        let stride = (extent.width * texel).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some(LABEL),
            size: u64::from(stride) * u64::from(extent.height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some(LABEL) });
        {
            let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some(LABEL),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(cards);
            pass.set_bind_group(0, &self.bind_group, &[]);
            pass.set_vertex_buffer(0, self.instances.slice(..));
            pass.draw(0..QUAD_VERTICES, 0..self.instance_count);
        }
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(extent.height),
                },
            },
            extent,
        );
        let drawn = queue.submit([encoder.finish()]);
        let sheet = Sheet {
            device: device.clone(),
            buffer,
            size: [extent.width, extent.height],
            stride: stride as usize,
            bgra,
        };
        shutter.run(Box::new(move || sheet.develop(drawn, develop)));
    }
}

struct Sheet {
    device: wgpu::Device,
    buffer: wgpu::Buffer,
    size: [u32; 2],
    stride: usize,
    bgra: bool,
}

impl Sheet {
    fn develop(self, drawn: wgpu::SubmissionIndex, develop: Develop) {
        let (sender, mapped) = std::sync::mpsc::channel();
        self.buffer.map_async(wgpu::MapMode::Read, .., move |result| {
            let _ = sender.send(result);
        });
        let waited =
            self.device.poll(wgpu::PollType::Wait { submission_index: Some(drawn), timeout: None });
        if waited.is_err() || !matches!(mapped.recv(), Ok(Ok(()))) {
            log::warn!("scene: the picker picture could not be read back");
            develop(None);
            return;
        }
        let texels = self.buffer.get_mapped_range(..);
        develop(Some(Frame {
            size: self.size,
            stride: self.stride,
            bgra: self.bgra,
            texels: &texels,
        }));
    }
}

#[cfg(test)]
#[path = "portrait_tests.rs"]
mod tests;
