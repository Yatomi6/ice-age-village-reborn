//! Mise en page des paragraphes dans une boîte du client.
//!
//! Métriques : aucune interligne native n’a été récupérée pour la police
//! bitmap `1_000` (`research/25`, `main.rs` : cellule de glyphe de 51 px,
//! `line_height` provisoire de 24 px). Les valeurs par défaut de
//! `ParagraphMetrics` sont donc des replis explicites (convention client C37,
//! confiance basse), remplaçables par une mesure décodée. Les largeurs sont
//! toujours mesurées par `measure`, la même fonction que le dessin.
use super::{ui_reborn::Bounds, Align, Color, Effect, Rect, Ui};

/// Interligne de repli à l’échelle 1 (repli documenté : pas d’interligne
/// native récupérée ; comporte la ligne de base à 75 %).
const FALLBACK_LINE_PITCH: f32 = 38.;
/// Position de la ligne de base dans l’interligne (repli client C37).
const FALLBACK_BASELINE: f32 = 0.75;

/// Métriques de mise en page d’un paragraphe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ParagraphMetrics {
    /// Hauteur d’une ligne à l’échelle 1, en unités de `measure`.
    pub line_pitch: f32,
    /// Part de l’interligne jusqu’à la ligne de base (0..1).
    pub baseline: f32,
    /// Échelle minimale lisible avant défilement explicite.
    pub min_scale: f32,
}

impl Default for ParagraphMetrics {
    fn default() -> Self {
        Self {
            line_pitch: FALLBACK_LINE_PITCH,
            baseline: FALLBACK_BASELINE,
            min_scale: super::ui_reborn::MIN_LABEL_SCALE,
        }
    }
}

impl ParagraphMetrics {
    fn sanitized(self) -> Self {
        Self {
            line_pitch: if self.line_pitch.is_finite() && self.line_pitch > 0. {
                self.line_pitch
            } else {
                FALLBACK_LINE_PITCH
            },
            baseline: if self.baseline.is_finite() {
                self.baseline.clamp(0., 1.)
            } else {
                FALLBACK_BASELINE
            },
            min_scale: if self.min_scale.is_finite() {
                self.min_scale.max(0.)
            } else {
                super::ui_reborn::MIN_LABEL_SCALE
            },
        }
    }
}

/// Résultat de mise en page. `top` est relatif au haut de la boîte.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct ParagraphLayout {
    pub lines: Vec<String>,
    pub scale: f32,
    pub leading: f32,
    pub top: f32,
    pub content_height: f32,
    pub view_height: f32,
    pub scroll: f32,
    pub max_scroll: f32,
    pub baseline: f32,
}

impl ParagraphLayout {
    /// Ordonnée (relative à `bounds.y`) de la ligne de base de `index`.
    pub(super) fn line_baseline(&self, index: usize) -> f32 {
        self.top + self.leading * (self.baseline + index as f32)
    }

    /// Indices des lignes dont la boîte tient entièrement dans le cadre.
    pub(super) fn visible_lines(&self) -> std::ops::Range<usize> {
        let eps = 0.001;
        let mut first = self.lines.len();
        let mut end = 0;
        for i in 0..self.lines.len() {
            let top = self.top + self.leading * i as f32;
            let bottom = top + self.leading;
            if top >= -eps && bottom <= self.view_height + eps {
                first = first.min(i);
                end = i + 1;
            }
        }
        if end == 0 {
            0..0
        } else {
            first..end
        }
    }
}

fn finite_non_negative(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.)
    } else {
        0.
    }
}

fn measured_width(measure: &dyn Fn(&str) -> f32, line: &str) -> f32 {
    finite_non_negative(measure(line))
}

/// Coupe un mot sans espace en morceaux qui tiennent dans `max_px` à `scale`.
fn split_word(word: &str, max_px: f32, scale: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut chunk = String::new();
    for c in word.chars() {
        let mut trial = chunk.clone();
        trial.push(c);
        if !chunk.is_empty() && measured_width(measure, &trial) * scale > max_px {
            chunks.push(std::mem::take(&mut chunk));
        }
        chunk.push(c);
    }
    chunks.push(chunk);
    chunks
}

/// Retour à la ligne aux espaces et sauts de ligne explicites. Si
/// `break_words` est vrai, un mot plus large que la ligne à `scale` est coupé
/// entre caractères.
fn wrap_paragraph(
    text: &str,
    max_px: f32,
    scale: f32,
    measure: &dyn Fn(&str) -> f32,
    break_words: bool,
) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let fits = |line: &str| measured_width(measure, line) * scale <= max_px;
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            let overlong = break_words && scale > 0. && !fits(word);
            if line.is_empty() || fits(&candidate) {
                if line.is_empty() && overlong {
                    let mut chunks = split_word(word, max_px, scale, measure);
                    if let Some(last) = chunks.pop() {
                        lines.extend(chunks);
                        line = last;
                    }
                } else {
                    line = candidate;
                }
            } else {
                lines.push(std::mem::take(&mut line));
                if overlong {
                    let mut chunks = split_word(word, max_px, scale, measure);
                    if let Some(last) = chunks.pop() {
                        lines.extend(chunks);
                        line = last;
                    } else {
                        line = word.to_string();
                    }
                } else {
                    line = word.to_string();
                }
            }
        }
        lines.push(line);
    }
    lines
}

/// Met en page un paragraphe dans `bounds`. Échelle ≤ `preferred`, bornée au
/// minimum lisible `metrics.min_scale` (ou `preferred` s’il est plus petit).
/// Si le contenu dépasse encore la hauteur, `max_scroll` donne l’amplitude
/// explicite de défilement et `scroll` est borné à `[0, max_scroll]`.
pub(super) fn layout_paragraph(
    text: &str,
    bounds: Rect,
    preferred: f32,
    measure: &dyn Fn(&str) -> f32,
    metrics: ParagraphMetrics,
    scroll: f32,
) -> ParagraphLayout {
    let metrics = metrics.sanitized();
    let w = finite_non_negative(bounds.w);
    let h = finite_non_negative(bounds.h);
    let preferred = if preferred.is_finite() {
        preferred.max(0.)
    } else {
        0.
    };
    let empty = |scale: f32| ParagraphLayout {
        lines: Vec::new(),
        scale,
        leading: metrics.line_pitch * scale,
        top: 0.,
        content_height: 0.,
        view_height: h,
        scroll: 0.,
        max_scroll: 0.,
        baseline: metrics.baseline,
    };
    if text.is_empty() || w <= 0. || h <= 0. || preferred <= 0. {
        return empty(preferred);
    }
    let mut lines = wrap_paragraph(text, w, preferred, measure, false);
    let widest = lines
        .iter()
        .map(|line| measured_width(measure, line))
        .fold(0., f32::max);
    let width_fit = if widest > 0. { w / widest } else { preferred };
    let height_fit = h / (metrics.line_pitch * lines.len().max(1) as f32);
    let fit = preferred.min(width_fit).min(height_fit);
    let fit = if fit.is_finite() { fit.max(0.) } else { 0. };
    let floor = preferred.min(metrics.min_scale);
    let (mut scale, overflow) = if fit >= floor {
        (fit, false)
    } else {
        // Contenu trop long ou mot plus large que la boîte à l’échelle
        // lisible : garder le minimum lisible, recouper aux espaces et couper
        // les mots sans espace, puis laisser un défilement explicite.
        (floor, true)
    };
    if overflow {
        lines = wrap_paragraph(text, w, scale, measure, true);
        let widest = lines
            .iter()
            .map(|line| measured_width(measure, line))
            .fold(0., f32::max);
        if widest * scale > w && widest > 0. {
            // Un seul caractère plus large que la boîte : descendre sans
            // jamais produire d’échelle négative.
            scale = (w / widest).min(scale).max(0.);
        }
    }
    let leading = metrics.line_pitch * scale;
    let content_height = leading * lines.len() as f32;
    let max_scroll = (content_height - h).max(0.);
    let scroll = if scroll.is_finite() {
        scroll.clamp(0., max_scroll)
    } else {
        0.
    };
    let top = if content_height <= h {
        (h - content_height) * 0.5
    } else {
        -scroll
    };
    ParagraphLayout {
        lines,
        scale,
        leading,
        top,
        content_height,
        view_height: h,
        scroll,
        max_scroll,
        baseline: metrics.baseline,
    }
}

/// Ancienne signature conservée pour le tutoriel : réduit l’échelle sans
/// plancher pour garder toutes les lignes dans la boîte (repli historique
/// C37). Les appelants qui doivent garder une échelle lisible ou un
/// défilement explicite passent par `layout_paragraph` /
/// `Ui::paragraph_scrolled`.
pub(super) fn paragraph(
    text: &str,
    bounds: Rect,
    preferred: f32,
    measure: &dyn Fn(&str) -> f32,
) -> (f32, Vec<String>) {
    let w = finite_non_negative(bounds.w);
    let h = finite_non_negative(bounds.h);
    let metrics = ParagraphMetrics::default().sanitized();
    let preferred = if preferred.is_finite() {
        preferred.max(0.)
    } else {
        0.
    };
    if text.is_empty() {
        return (preferred, Vec::new());
    }
    if w <= 0. || h <= 0. || preferred <= 0. {
        return (0., Vec::new());
    }
    let lines = super::ui_reborn::wrap_label(text, w, preferred, measure);
    let widest = lines
        .iter()
        .map(|s| measured_width(measure, s))
        .fold(0., f32::max);
    let width_fit = if widest > 0. { w / widest } else { preferred };
    let height_fit = h / (metrics.line_pitch * lines.len().max(1) as f32);
    let scale = preferred.min(width_fit).min(height_fit);
    let scale = if scale.is_finite() { scale.max(0.) } else { 0. };
    (scale, lines)
}

impl Ui<'_, '_> {
    pub fn paragraph(
        &self,
        bounds: Bounds,
        text: &str,
        preferred: f32,
        color: Color,
        align: Align,
        fx: Effect,
    ) {
        self.paragraph_scrolled(bounds, text, preferred, color, align, fx, 0.);
    }

    /// Paragraphe avec défilement vertical explicite (`scroll` en pixels
    /// logiques, borné à `max_scroll`). Seules les lignes entièrement dans la
    /// boîte sont dessinées.
    #[allow(clippy::too_many_arguments)]
    pub fn paragraph_scrolled(
        &self,
        bounds: Bounds,
        text: &str,
        preferred: f32,
        color: Color,
        align: Align,
        fx: Effect,
        scroll: f32,
    ) {
        let text = super::renderable(text, self.font, self.lang);
        let layout = layout_paragraph(
            &text,
            bounds.rect(),
            preferred,
            &|s| self.font.line_width(s),
            ParagraphMetrics::default(),
            scroll,
        );
        let x = match align {
            Align::Left => bounds.x,
            Align::Center => bounds.x + bounds.w * 0.5,
            Align::Right => bounds.x + bounds.w,
        };
        for i in layout.visible_lines() {
            self.text(
                &layout.lines[i],
                x,
                bounds.y + layout.line_baseline(i),
                layout.scale,
                color,
                align,
                fx,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESOLUTIONS: [(f32, f32); 4] =
        [(938., 522.), (1168., 730.), (1280., 720.), (1024., 768.)];

    /// Mesure synthétique : 10 unités par scalaire Unicode, sans cache.
    fn measure(s: &str) -> f32 {
        s.chars().count() as f32 * 10.
    }

    fn box_at(res: (f32, f32), frac: [f32; 4]) -> Rect {
        Rect::new(
            res.0 * frac[0],
            res.1 * frac[1],
            res.0 * frac[2],
            res.1 * frac[3],
        )
    }

    fn assert_readable_inside(
        layout: &ParagraphLayout,
        bounds: Rect,
        measure: &dyn Fn(&str) -> f32,
        min_scale: f32,
    ) {
        assert!(layout.scale >= min_scale - 1e-6, "échelle {}", layout.scale);
        assert!(!layout.lines.is_empty());
        for line in &layout.lines {
            assert!(
                measure(line) * layout.scale <= bounds.w + 0.001,
                "{line:?} : {}×{}",
                measure(line),
                layout.scale
            );
        }
        assert_eq!(layout.visible_lines(), 0..layout.lines.len());
        let last_baseline = layout.line_baseline(layout.lines.len() - 1);
        assert!(last_baseline <= bounds.h + 0.001);
        let last_bottom = layout.top + layout.leading * layout.lines.len() as f32;
        assert!(last_bottom <= bounds.h + 0.001);
        assert!(last_bottom >= -0.001);
    }

    #[test]
    fn long_title_and_multiple_paragraphs_stay_inside_at_useful_sizes() {
        let metrics = ParagraphMetrics::default();
        let title = "Le village enneigé des mammouths";
        let body = "Premier paragraphe assez long pour tenir sur plusieurs lignes.\n\nDeuxième paragraphe avec un titre long.\nTroisième ligne courte.";
        for res in RESOLUTIONS {
            let title_box = box_at(res, [0.1, 0.08, 0.8, 0.14]);
            let title_layout = layout_paragraph(title, title_box, 1., &measure, metrics, 0.);
            assert_readable_inside(&title_layout, title_box, &measure, metrics.min_scale);
            let body_box = box_at(res, [0.1, 0.25, 0.8, 0.5]);
            let body_layout = layout_paragraph(body, body_box, 0.8, &measure, metrics, 0.);
            assert_readable_inside(&body_layout, body_box, &measure, metrics.min_scale);
            // Paragraphes séparés : la ligne vide est conservée.
            assert!(body_layout.lines.iter().any(|line| line.is_empty()));
            assert_eq!(body_layout.max_scroll, 0.);
        }
    }

    #[test]
    fn unbroken_word_keeps_readable_scale_and_scrolls_explicitly() {
        let metrics = ParagraphMetrics::default();
        let word = "Donaudampfschifffahrtsgesellschaftskapitän".repeat(12);
        for res in RESOLUTIONS {
            let bounds = box_at(res, [0.1, 0.1, 0.5, 0.06]);
            let layout = layout_paragraph(&word, bounds, 1., &measure, metrics, 0.);
            assert!(
                layout.scale >= metrics.min_scale - 1e-6,
                "échelle {}",
                layout.scale
            );
            for line in &layout.lines {
                assert!(measure(line) * layout.scale <= bounds.w + 0.001, "{line:?}");
            }
            assert!(layout.max_scroll > 0.);
            assert_eq!(layout.scroll, 0.);
            let scrolled =
                layout_paragraph(&word, bounds, 1., &measure, metrics, layout.max_scroll);
            assert!((scrolled.scroll - scrolled.max_scroll).abs() < 0.001);
            let visible = scrolled.visible_lines();
            assert!(!visible.is_empty());
            let last = visible.end - 1;
            let bottom = scrolled.top + scrolled.leading * (last + 1) as f32;
            assert!(bottom <= bounds.h + 0.001);
        }
    }

    #[test]
    fn scrolled_paragraph_clamps_scroll_and_keeps_last_line_inside() {
        let metrics = ParagraphMetrics::default();
        let bounds = Rect::new(0., 0., 120., 90.);
        let text = (0..12)
            .map(|i| format!("ligne {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let layout = layout_paragraph(&text, bounds, 1., &measure, metrics, 9999.);
        assert!(layout.max_scroll > 0.);
        assert!((layout.scroll - layout.max_scroll).abs() < 0.001);
        let visible = layout.visible_lines();
        assert!(!visible.is_empty());
        assert_eq!(visible.end, layout.lines.len());
        let bottom = layout.top + layout.leading * visible.end as f32;
        assert!(bottom <= bounds.h + 0.001);
        let top = layout.top + layout.leading * visible.start as f32;
        assert!(top >= -0.001);
        let top_layout = layout_paragraph(&text, bounds, 1., &measure, metrics, -50.);
        assert_eq!(top_layout.scroll, 0.);
        assert_eq!(top_layout.top, 0.);
    }

    #[test]
    fn empty_text_and_invalid_bounds_draw_nothing() {
        let metrics = ParagraphMetrics::default();
        let bounds = Rect::new(10., 20., 200., 100.);
        for (text, b, preferred) in [
            ("", bounds, 1.),
            ("abc", Rect::new(0., 0., 0., 100.), 1.),
            ("abc", Rect::new(0., 0., 200., -5.), 1.),
            ("abc", Rect::new(0., 0., f32::NAN, 100.), 1.),
            ("abc", bounds, -1.),
            ("abc", bounds, f32::NAN),
        ] {
            let layout = layout_paragraph(text, b, preferred, &measure, metrics, 0.);
            assert!(layout.lines.is_empty());
            assert!(layout.scale.is_finite() && layout.scale >= 0.);
            assert_eq!(layout.content_height, 0.);
            assert!(layout.visible_lines().is_empty());
        }
        let (scale, lines) = paragraph("", bounds, 1., &measure);
        assert!(lines.is_empty());
        assert!(scale.is_finite() && scale >= 0.);
        let (scale, lines) = paragraph("abc", Rect::new(0., 0., 0., 100.), 1., &measure);
        assert!(lines.is_empty());
        assert_eq!(scale, 0.);
    }

    #[test]
    fn legacy_paragraph_keeps_last_line_inside_for_long_text() {
        let bounds = Rect::new(0., 0., 180., 80.);
        for text in [
            "titre long sans retour",
            "premier\n\ndeuxième",
            "anticonstitutionnellement",
            "",
        ] {
            let (scale, lines) = paragraph(text, bounds, 1., &measure);
            assert!(scale.is_finite() && scale >= 0.);
            for line in &lines {
                assert!(measure(line) * scale <= bounds.w + 0.001);
            }
            assert!(lines.len() as f32 * FALLBACK_LINE_PITCH * scale <= bounds.h + 0.001);
        }
    }
}
