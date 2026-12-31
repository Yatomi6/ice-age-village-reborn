//! 0052c620, profil complet de P19 (research/253).
use super::*;
use reborn_formats::bsprite::{
    decode_bsprite, fmodule_index, parse_bsprite_extra_flags, BspriteImage, Module,
};

const SPRITE: u16 = 607; // /58 entrée 7
const CLOUDS: usize = 8;
const SCALE: f32 = SHOP_WORLD_SCALE * 0.5; // 004c78b8, 0052c6f8

pub(in crate::loading) fn amz_image(
    cache: &Path,
    parts: &[&str],
    index: usize,
) -> Option<(BspriteImage, u32)> {
    let mut bytes = Vec::new();
    for part in parts {
        bytes.extend(std::fs::read(cache.join("amz").join(part)).ok()?);
    }
    let entry = reborn_formats::aurora::compressed_entry(&bytes, index)?;
    Some((decode_bsprite(&entry)?, parse_bsprite_extra_flags(&entry)?))
}

pub(super) struct Panorama {
    speed: f32,
    span: f32,
}

// 004c75f0, 0067672c : le décalage avance jusqu'au coin gauche inclus.
fn cloud_offset(span: f32, distance: f32) -> f32 {
    let half = (span * 0.5).trunc();
    GRID.project(SHOP_BACKDROP_CORNERS[0])[0] as f32 - half + distance % half
}

impl Panorama {
    pub(super) fn load(cache: &Path, sheets: &mut BTreeMap<u16, Sheet>) -> Option<Self> {
        let (image, _) = amz_image(cache, &["58.split_0001", "58.split_0002"], 7)?;
        let header = image.header;
        for index in [0, CLOUDS] {
            let frame = header.frames.get(index)?;
            let first = usize::from(frame.first_fmodule);
            for fm in header
                .fmodules
                .get(first..first + usize::from(frame.fmodule_count))?
            {
                header.modules.get(fmodule_index(fm))?;
            }
        }
        let span = f32::from(header.frames.get(CLOUDS)?.bounds?.w);
        let speed = reborn_formats::tables::parse_indexed_floats(
            &std::fs::read(cache.join("tables/21_000.bin")).ok()?,
        )?
        .into_iter()
        .find(|v| v.index == 0x1d0)?
        .value;
        if span < 2. || !speed.is_finite() {
            return None;
        }
        let texture = Texture2D::from_rgba8(header.width, header.height, &image.rgba);
        sheets.insert(
            SPRITE,
            Sheet {
                header,
                texture,
                factor: 1.,
            },
        );
        Some(Self { speed, span })
    }

    pub(super) fn paint<'a>(
        &self,
        sheets: &'a BTreeMap<u16, Sheet>,
        items: &mut Vec<Item<'a>>,
        view: Viewport,
        width: u32,
        horizon: f32,
        elapsed: u64,
    ) {
        let header = &sheets[&SPRITE].header;
        let atlas = Atlas {
            id: SPRITE.into(),
            header,
        };
        let x = ((width / 2) as f32 - SHOP_CENTER[0] * SHOP_WORLD_SCALE).trunc();
        let y = horizon.trunc();
        // Le compositeur traite les images. Les rectangles 0xf7 de la frame 0
        // s'arrêtent au-dessus du pavage, sous le voile de l'horizon.
        let frame = header.frames[0];
        let first = frame.first_fmodule as usize;
        for fm in &header.fmodules[first..first + frame.fmodule_count as usize] {
            let Module::Gradient {
                start,
                end,
                direction: 3,
                w,
                h,
            } = header.modules[fmodule_index(fm)]
            else {
                continue;
            };
            let origin = vec2(x, y) + vec2(fm.x as f32, fm.y as f32) * SCALE;
            let extent = vec2(w as f32, h as f32) * SCALE;
            if origin.x + extent.x <= 0.
                || origin.y + extent.y <= 0.
                || origin.x >= width as f32
                || origin.y >= REFERENCE_HEIGHT
            {
                continue;
            }
            let rect = view.project(reborn_render::Rect {
                origin: origin.to_array(),
                size: extent.to_array(),
            });
            let a = Vec2::from(rect.origin);
            let b = a + Vec2::from(rect.size);
            let vertex = |x, y, color: u32| {
                let [alpha, r, g, b] = color.to_be_bytes();
                Vertex::new(x, y, 0., 0., 0., Color::from_rgba(r, g, b, alpha))
            };
            draw_mesh(&Mesh {
                vertices: vec![
                    vertex(a.x, a.y, start),
                    vertex(b.x, a.y, start),
                    vertex(b.x, b.y, end),
                    vertex(a.x, b.y, end),
                ],
                indices: vec![0, 1, 2, 0, 2, 3],
                texture: None,
            });
        }
        let mut push = |index, left| {
            let mut item = Item::new(Content::Frame(atlas, index), [left, y]);
            item.scale = [SCALE; 2];
            items.push(item);
        };
        push(0, x);
        let offset = cloud_offset(self.span, self.speed * elapsed as f32 * 0.001);
        let left = (width as f32 / 2. - SHOP_CENTER[0] * SHOP_WORLD_SCALE
            + offset.trunc() * SHOP_WORLD_SCALE)
            .trunc();
        for i in 0..9 {
            push(CLOUDS, left + i as f32 * self.span * SCALE);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clouds_repeat_after_half_the_frame_width() {
        let start = cloud_offset(200., 0.);
        assert_eq!(cloud_offset(200., 25.), start + 25.);
        assert_eq!(cloud_offset(200., 125.), start + 25.);
    }
}
