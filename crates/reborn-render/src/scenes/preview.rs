use super::{Kind, Navigation, Scene};
use crate::svg::{num, push_escaped, push_header};
use crate::{Effect, SvgOptions, Transition};
use std::fmt::Write;

impl Scene {
    /// Standalone wireframe at reference resolution, independent of atlas availability.
    pub fn to_svg(&self) -> String {
        preview(&[(self, Effect::VISIBLE)])
    }

    fn paint(&self, out: &mut String, effect: Effect) {
        let [dx, dy] = effect.offset.map(num);
        writeln!(
            out,
            r#"<g data-screen="{:?}" opacity="{}" transform="translate({dx} {dy})">"#,
            self.screen,
            num(effect.alpha)
        )
        .unwrap();
        for (i, e) in self.elements().iter().enumerate() {
            let (role, label, color) = match &e.kind {
                Kind::Panel => ("panel", None, "#f1f5f9"),
                Kind::Text(s) => ("text", Some(s), "none"),
                Kind::Sprite(s) => ("sprite", Some(s), "#dde7ee"),
                Kind::Button { label, enabled, .. } => (
                    "button",
                    Some(label),
                    if *enabled { "#bae6fd" } else { "#cbd5e1" },
                ),
            };
            let focused = self.focus() == Some(i);
            let stroke = if focused { "#c2410c" } else { "#64748b" };
            let [x, y] = e.rect.origin.map(num);
            let [w, h] = e.rect.size.map(num);
            writeln!(out,r#"<svg x="{x}" y="{y}" width="{w}" height="{h}" overflow="hidden" data-index="{i}" data-kind="{role}" data-focus="{focused}" data-active="{}">"#, e.action().is_some()).unwrap();
            writeln!(out,r#"<rect width="100%" height="100%" fill="{color}" stroke="{stroke}" stroke-width="{}"/>"#,if focused {6} else {2}).unwrap();
            if let Some(label) = label {
                out.push_str(r##"<text x="50%" y="50%" text-anchor="middle" dominant-baseline="central" font-family="sans-serif" font-size="12" fill="#172554">"##);
                push_escaped(out, label);
                out.push_str("</text>\n");
            }
            out.push_str("</svg>\n");
        }
        out.push_str("</g>\n");
    }
}

impl Navigation {
    /// Inspect a transition at a caller-selected instant.
    pub fn to_svg(&self, transition: Transition, elapsed_ms: u64) -> String {
        preview(&self.layers(transition, elapsed_ms))
    }
}

fn preview(layers: &[(&Scene, Effect)]) -> String {
    let mut out = String::new();
    push_header(&mut out, SvgOptions::new(Scene::REFERENCE));
    for (scene, effect) in layers {
        if effect.offset.iter().all(|v| v.is_finite()) {
            scene.paint(&mut out, *effect);
        }
    }
    out.push_str("</svg>\n");
    out
}
