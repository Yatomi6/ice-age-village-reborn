//! Pure screen composition in reference pixels. See research/37-reborn-render.md.
pub mod scenes;
mod layout;
pub use layout::*;
mod svg;
pub use svg::*;
mod text;
use reborn_core::anim::{module_placement, packed_index, Timeline};
use reborn_formats::bsprite::{BspriteHeader, FModule, Module};
pub use text::*;

/// Texture handle owned by the caller, with the corresponding decoded geometry.
#[derive(Clone, Copy)]
pub struct Atlas<'a> {
    pub id: u32,
    pub header: &'a BspriteHeader,
}

#[derive(Clone, Copy)]
pub enum Content<'a> {
    Frame(Atlas<'a>, usize),
    Animation {
        atlas: Atlas<'a>,
        index: usize,
        elapsed_ms: u64,
        tick_ms: u32,
        plays: u32,
    },
    Text(&'a Font<'a>, &'a str, Align),
}

/// Origin is the sprite pivot or first line pen. Scale is local to the item.
#[derive(Clone, Copy)]
pub struct Item<'a> {
    pub layer: i32,
    pub depth: i32,
    pub origin: [f32; 2],
    pub scale: [f32; 2],
    /// Internal transform flags. Use reborn_core::anim::transform_flags for external codes.
    pub flags: u8,
    pub effect: Effect,
    pub content: Content<'a>,
}

impl<'a> Item<'a> {
    pub fn new(content: Content<'a>, origin: [f32; 2]) -> Self {
        Self {
            content,
            origin,
            scale: [1.; 2],
            layer: 0,
            depth: 0,
            flags: 0,
            effect: Effect::VISIBLE,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Draw {
    pub texture: u32,
    /// Atlas pixels, unaffected by viewport scaling.
    pub source: Rect,
    /// Screen bounds after rotation.
    pub destination: Rect,
    pub flags: u8,
    pub alpha: f32,
}

/// A draw command together with the input item that produced it.
pub(crate) struct TracedDraw {
    pub item: usize,
    pub draw: Draw,
}

/// Ascending layer and signed depth. As in R1, later items precede equal keys.
/// Each item's modules stay together, in frame order.
pub fn compose(view: Viewport, items: &[Item<'_>]) -> Vec<Draw> {
    compose_traced(view, items)
        .into_iter()
        .map(|traced| traced.draw)
        .collect()
}

pub(crate) fn compose_traced(view: Viewport, items: &[Item<'_>]) -> Vec<TracedDraw> {
    let mut sorted: Vec<_> = items.iter().enumerate().rev().collect();
    sorted.sort_by_key(|(_, item)| (item.layer, item.depth));
    let mut output = Vec::new();
    for (index, &item) in sorted {
        if item.effect.alpha <= 0. {
            continue;
        }
        let mut painter = Painter {
            view,
            item,
            item_index: index,
            output: &mut output,
        };
        match item.content {
            Content::Frame(atlas, index) => {
                painter.frame(atlas, index, item.origin, item.flags, false)
            }
            Content::Animation {
                atlas,
                index,
                elapsed_ms,
                tick_ms,
                plays,
            } => {
                let h = atlas.header;
                let Some(timeline) = h
                    .anims
                    .get(index)
                    .and_then(|a| Timeline::new(*a, &h.aframes, h.frames.len(), tick_ms))
                else {
                    continue;
                };
                let pose = timeline.sample(elapsed_ms, plays);
                if let Some(frame) = pose.frame {
                    let (origin, flags) = pose.placement(item.origin, item.scale, 1., item.flags);
                    painter.frame(atlas, frame, origin, flags, false);
                }
            }
            Content::Text(font, string, align) => font.paint(&mut painter, string, align),
        }
    }
    output
}

struct Painter<'a, 'b> {
    view: Viewport,
    item: Item<'a>,
    item_index: usize,
    output: &'b mut Vec<TracedDraw>,
}

fn parts(h: &BspriteHeader, index: usize) -> Option<&[FModule]> {
    let f = h.frames.get(index)?;
    let start = usize::from(f.first_fmodule);
    h.fmodules.get(start..start + usize::from(f.fmodule_count))
}

impl Painter<'_, '_> {
    fn frame(&mut self, atlas: Atlas<'_>, index: usize, origin: [f32; 2], parent: u8, font: bool) {
        let header = atlas.header;
        let Some(modules) = parts(header, index) else {
            return;
        };
        for (rank, &fm) in modules.iter().enumerate() {
            let packed = packed_index(fm.module, fm.flags);
            // F2 sequential font exception (reborn_formats::bsprite::compose_frame).
            let module = if font
                && index >= 2
                && rank == 1
                && modules.len() == 2
                && header.flags & (1 << 20) == 0
                && header.frames.len() == header.modules.len() + 1
                && matches!(header.modules.first(), Some(Module::Marker { .. }))
                && modules[0].module == 0
                && packed == (index - 1) % 1024
            {
                index - 1
            } else {
                packed
            };
            let Some(&Module::Image { x, y, w, h }) = header.modules.get(module) else {
                continue;
            };
            if x < 0
                || y < 0
                || w == 0
                || h == 0
                || x as i32 + w as i32 > header.width as i32
                || y as i32 + h as i32 > header.height as i32
            {
                continue;
            }
            let (delta, flags) = module_placement(fm, [w, h], parent);
            let source = Rect {
                origin: [x as f32, y as f32],
                size: [w as f32, h as f32],
            };
            let mut size = source.size;
            if flags & 4 != 0 {
                size.swap(0, 1);
            }
            let item = self.item;
            let destination = self.view.project(Rect {
                origin: std::array::from_fn(|i| {
                    origin[i] + delta[i] as f32 * item.scale[i] + item.effect.offset[i]
                }),
                size: std::array::from_fn(|i| size[i] * item.scale[i]),
            });
            self.output.push(TracedDraw {
                item: self.item_index,
                draw: Draw {
                    texture: atlas.id,
                    source,
                    destination,
                    flags,
                    alpha: item.effect.alpha.clamp(0., 1.),
                },
            });
        }
    }
}

#[cfg(test)]
mod tests;
