//! Pure screen composition in reference pixels. See research/37-reborn-render.md.
mod layout;
pub mod scenes;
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
            // Parent × module composition (research/32 §Transformations): the
            // offset comes from the parent masks placed before the module's own
            // nibble is XORed in (0x78c64c then 0x78c7f0), and that XOR gives
            // the draw orientation. The destination size follows the composed
            // quarter turn (research/37: dimensions already swapped).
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

/// ART03 — parent and child transform composition. Synthetic atlases only.
#[cfg(test)]
mod transform_tests {
    use super::*;
    use reborn_formats::bsprite::{AFrame, Anim, Frame};

    /// One frame, one FModule. The atlas module sits at (2, 3) with the given
    /// size; the FModule offset is the local rect placed by the transforms.
    fn sprite(offset: [i16; 2], size: [i16; 2], fmodule_flags: u8) -> BspriteHeader {
        let [w, h] = size;
        BspriteHeader {
            flags: 0,
            width: 64,
            height: 64,
            image_size: 0,
            tail_meta: 0,
            pixel_format: None,
            header_len: 0,
            rects: vec![],
            modules: vec![Module::Image {
                x: 2,
                y: 3,
                w: w as u16,
                h: h as u16,
            }],
            fmodules: vec![FModule {
                module: 0,
                x: offset[0],
                y: offset[1],
                flags: fmodule_flags,
            }],
            frames: vec![Frame {
                first_fmodule: 0,
                fmodule_count: 1,
                rect_count: 0,
                bounds: None,
                collision: None,
            }],
            anims: vec![Anim {
                first_aframe: 0,
                aframe_count: 1,
            }],
            aframes: vec![AFrame {
                frame: 0,
                time: 1,
                x: 0,
                y: 0,
                flags: 0,
            }],
        }
    }

    #[test]
    fn ground_contact_tracks_pose_offset_once_at_each_zoom() {
        // Bottom centre is the synthetic foot. Pose 1 compensates the
        // new frame's local offset, pose 2 deliberately moves the foot.
        let mut h = sprite([-2, -6], [4, 6], 0);
        h.fmodules.push(FModule {
            x: -5,
            y: -8,
            ..h.fmodules[0]
        });
        h.frames.push(Frame {
            first_fmodule: 1,
            ..h.frames[0]
        });
        h.anims[0].aframe_count = 3;
        h.aframes.push(AFrame {
            frame: 1,
            x: 3,
            y: 2,
            ..h.aframes[0]
        });
        h.aframes.push(AFrame {
            frame: 1,
            x: 5,
            y: 1,
            ..h.aframes[0]
        });
        for zoom in [0.5, 1., 2.] {
            for (flags, sign) in [(0, 1.), (1, -1.)] {
                for (elapsed_ms, dx, dy) in [(0, 0., 0.), (1, 0., 0.), (2, 2., -1.)] {
                    let content = Content::Animation {
                        atlas: Atlas { id: 0, header: &h },
                        index: 0,
                        elapsed_ms,
                        tick_ms: 1,
                        plays: 0,
                    };
                    let mut item = Item::new(content, [32., 30.]);
                    item.scale = [zoom; 2];
                    item.flags = flags;
                    let draws = compose(identity(), &[item]);
                    assert_eq!(draws.len(), 1);
                    let rect = &draws[0].destination;
                    let foot = [
                        rect.origin[0] + rect.size[0] / 2.,
                        rect.origin[1] + rect.size[1],
                    ];
                    assert_eq!(foot, [32. + sign * zoom * dx, 30. + zoom * dy]);
                }
            }
        }
    }

    fn identity() -> Viewport {
        Viewport::new([64, 64], [64, 64]).unwrap()
    }

    /// Independent reference of the documented composition (research/32
    /// §Transformations, research/37): the local rect corners are reflected
    /// about the pivot by the parent masks and turned clockwise by the parent's
    /// quarter turn; the module's own low nibble is XORed into the draw flags
    /// (0x78bec8, 0x78c7f0), so only its quarter turn can still swap the
    /// destination dimensions. Scaling is per axis, then the origin translates.
    fn reference_box(
        origin: [f32; 2],
        scale: [f32; 2],
        rect: [f32; 4],
        parent: u8,
        module_flags: u8,
    ) -> Rect {
        let [x, y, w, h] = rect;
        let mut min = [f32::MAX; 2];
        let mut max = [f32::MIN; 2];
        for [mut px, mut py] in [[x, y], [x + w, y], [x, y + h], [x + w, y + h]] {
            if parent & 1 != 0 {
                px = -px;
            }
            if parent & 2 != 0 {
                py = -py;
            }
            if parent & 4 != 0 {
                let step = px;
                px = -py;
                py = step;
            }
            for (axis, value) in [px, py].into_iter().enumerate() {
                min[axis] = min[axis].min(value);
                max[axis] = max[axis].max(value);
            }
        }
        // The destination dimensions follow the composed quarter turn; the
        // parent's own quarter turn has already entered the corners above.
        let rotated = (parent ^ (module_flags & 15)) & 4 != 0;
        let size = if rotated { [h, w] } else { [w, h] };
        Rect {
            origin: [origin[0] + min[0] * scale[0], origin[1] + min[1] * scale[1]],
            size: [size[0] * scale[0], size[1] * scale[1]],
        }
    }

    fn draws(item: Item<'_>) -> Vec<Draw> {
        compose(identity(), &[item])
    }

    #[test]
    fn draw_flags_are_the_xor_of_parent_and_module() {
        let header = sprite([1, -1], [5, 7], 0);
        for parent in 0..16u8 {
            for low in 0..16u8 {
                // Bits 4 and 5 of the FModule flags are ignored by the palette
                // index but must not reach the draw orientation.
                for noise in [0u8, 0x10, 0x20, 0x30] {
                    let mut h = header.clone();
                    h.fmodules[0].flags = low | noise;
                    let mut item =
                        Item::new(Content::Frame(Atlas { id: 1, header: &h }, 0), [0.; 2]);
                    item.flags = parent;
                    assert_eq!(
                        draws(item)[0].flags,
                        parent ^ low,
                        "parent {parent:#x} module {low:#x} noise {noise:#x}"
                    );
                }
            }
        }
    }

    #[test]
    fn destination_box_is_the_transformed_module_for_all_flag_pairs() {
        // Non-square module, negative FModule offsets, negative item origin,
        // non-unit per-axis scale.
        let offset = [-6i16, -3];
        let size = [5i16, 7];
        let origin = [-13.5f32, -7.25];
        let scale = [2.0f32, 0.5];
        let local = [
            offset[0] as f32,
            offset[1] as f32,
            size[0] as f32,
            size[1] as f32,
        ];
        for parent in 0..16u8 {
            for low in 0..16u8 {
                let h = sprite(offset, size, low);
                let mut item = Item::new(Content::Frame(Atlas { id: 1, header: &h }, 0), origin);
                item.flags = parent;
                item.scale = scale;
                let output = draws(item);
                assert_eq!(output.len(), 1, "parent {parent:#x} module {low:#x}");
                let expected = reference_box(origin, scale, local, parent, low);
                let got = output[0].destination;
                for axis in 0..2 {
                    assert!(
                        (got.origin[axis] - expected.origin[axis]).abs() < 1e-4,
                        "origin axis {axis}: parent {parent:#x} module {low:#x}: {got:?} != {expected:?}"
                    );
                    assert!(
                        (got.size[axis] - expected.size[axis]).abs() < 1e-4,
                        "size axis {axis}: parent {parent:#x} module {low:#x}: {got:?} != {expected:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn mirrored_and_rotated_boxes_keep_the_parent_pivot() {
        // Parent reflections use the module's own width and height, so the
        // mirrored box stays the exact image of the local rect; the parent
        // quarter turn rotates it about the pivot.
        let header = sprite([1, -1], [5, 7], 0);
        let cases: [(u8, Rect); 6] = [
            (
                0,
                Rect {
                    origin: [1., -1.],
                    size: [5., 7.],
                },
            ),
            (
                1,
                Rect {
                    origin: [-6., -1.],
                    size: [5., 7.],
                },
            ),
            (
                2,
                Rect {
                    origin: [1., -6.],
                    size: [5., 7.],
                },
            ),
            (
                3,
                Rect {
                    origin: [-6., -6.],
                    size: [5., 7.],
                },
            ),
            (
                4,
                Rect {
                    origin: [-6., 1.],
                    size: [7., 5.],
                },
            ),
            (
                5,
                Rect {
                    origin: [-6., -6.],
                    size: [7., 5.],
                },
            ),
        ];
        for (parent, expected) in cases {
            let mut item = Item::new(
                Content::Frame(
                    Atlas {
                        id: 1,
                        header: &header,
                    },
                    0,
                ),
                [0.; 2],
            );
            item.flags = parent;
            let got = draws(item)[0].destination;
            assert_eq!(got, expected, "parent {parent:#x}");
        }
    }

    #[test]
    fn module_quarter_turn_swaps_the_size_at_the_parent_anchor() {
        // Client convention (0x78c64c before 0x78c7f0): a module carrying its
        // own quarter turn keeps the anchor placed by the parent and only swaps
        // its destination dimensions. Documented as an open point in the note:
        // rotating the box about the pivot would give (-6, 1) instead.
        let header = sprite([1, -1], [5, 7], 4);
        let output = draws(Item::new(
            Content::Frame(
                Atlas {
                    id: 1,
                    header: &header,
                },
                0,
            ),
            [0.; 2],
        ));
        assert_eq!(output[0].flags, 4);
        assert_eq!(
            output[0].destination,
            Rect {
                origin: [1., -1.],
                size: [7., 5.]
            }
        );
        // Two quarter turns cancel in the client XOR rule: no rotation flag.
        let mut item = Item::new(
            Content::Frame(
                Atlas {
                    id: 1,
                    header: &header,
                },
                0,
            ),
            [0.; 2],
        );
        item.flags = 4;
        let output = draws(item);
        assert_eq!(output[0].flags, 0);
        assert_eq!(
            output[0].destination,
            Rect {
                origin: [-6., 1.],
                size: [5., 7.]
            }
        );
    }

    #[test]
    fn animation_pose_and_module_transforms_compose() {
        // The AFrame flags act as the parent of the frame's modules, after the
        // item flags; the AFrame offset keeps the pivot and is reflected by the
        // item masks before per-axis scaling.
        let mut h = sprite([1, -1], [5, 7], 4);
        h.aframes[0] = AFrame {
            frame: 0,
            time: 1,
            x: -4,
            y: 2,
            flags: 1,
        };
        let mut item = Item::new(
            Content::Animation {
                atlas: Atlas { id: 1, header: &h },
                index: 0,
                elapsed_ms: 0,
                tick_ms: 1,
                plays: 0,
            },
            [-10., 5.],
        );
        item.flags = 2;
        item.scale = [3., 1.];
        let output = draws(item);
        // Parent for the module: item 2 XOR AFrame 1 = 3 (both reflections).
        // Module 4 XOR 3 = 7 -> quarter turn plus both reflections.
        assert_eq!(output[0].flags, 7);
        // AFrame offset: x -4 scaled by 3 with no X reflection, y +2 negated
        // by the item's Y reflection.
        let origin = [-10. - 4. * 3., 5. - 2.];
        let expected = reference_box(origin, [3., 1.], [1., -1., 5., 7.], 3, 4);
        assert_eq!(output[0].destination, expected);
    }
}
