use bevy::{
    prelude::*,
    image::ImageSampler,
    asset::RenderAssetUsages,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Resource)]
pub struct Atlas {
    pub image: Handle<Image>,
    tiles: u32,
}

impl Atlas {
    pub fn span(&self, id: u8) -> (f32, f32) {
        let tiles = self.tiles as f32;
        ((id - 1) as f32 / tiles, id as f32 / tiles)
    }

    pub fn rect(&self, id: u8) -> Rect {
        Rect::new((id - 1) as f32 * 16.0, 0.0, id as f32 * 16.0, 16.0)
    }
}

pub fn make(images: &mut Assets<Image>) -> Atlas {
    let bases = [[78, 102, 102], [115, 128, 128], [235, 235, 235]];
    let tiles = bases.len() as u32;
    let mut data = Vec::new();
    for y in 0..16 {
        for x in 0..tiles * 16 {
            let (tile, px) = (x / 16, x % 16);
            let edge = px == 0 || px == 15 || y == 0 || y == 15;
            let mut shade = 0.85 + 0.3 * noise(px, y, tile);
            if edge {
                shade *= 0.75;
            }
            for c in bases[tile as usize] {
                data.push((c as f32 * shade).min(255.0) as u8);
            }
            data.push(255);
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: tiles * 16,
            height: 16,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::nearest();
    Atlas {
        image: images.add(image),
        tiles,
    }
}

fn noise(x: u32, y: u32, tile: u32) -> f32 {
    let mut h =
        x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263) ^ tile.wrapping_mul(2246822519);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 255) as f32 / 255.0
}
