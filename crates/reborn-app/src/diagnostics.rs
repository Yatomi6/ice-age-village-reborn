use macroquad::prelude::*;
use std::{env, fs, io::Write, path::PathBuf, sync::OnceLock};
const LEVELS: [&str; 6] = ["off", "error", "warn", "info", "debug", "trace"];
static CONFIG: OnceLock<(usize, Option<PathBuf>)> = OnceLock::new();
pub fn log(level: usize, message: std::fmt::Arguments<'_>) {
    let (limit, path) = CONFIG.get_or_init(|| {
        let filter = env::var("REBORN_LOG").unwrap_or_default();
        (
            LEVELS
                .iter()
                .position(|v| v.eq_ignore_ascii_case(&filter))
                .unwrap_or(3),
            env::var_os("REBORN_LOG_FILE").map(PathBuf::from),
        )
    });
    if level > *limit {
        return;
    }
    let line = format!("{} [{}] {}", super::now_ms(), LEVELS[level], message);
    eprintln!("{line}");
    if let Some(path) = path {
        let result = (|| -> std::io::Result<()> {
            if fs::metadata(path).is_ok_and(|m| m.len() >= 2_000_000) {
                let mut old = path.as_os_str().to_owned();
                old.push(".1");
                fs::rename(path, old)?;
            }
            writeln!(
                fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)?,
                "{line}"
            )
        })();
        if let Err(e) = result {
            eprintln!("log file: {e}")
        }
    }
}

#[derive(Default)]
pub struct Monitor {
    visible: bool,
    pub bounds: bool,
    frames: Vec<f32>,
    summary: String,
    remaining: Option<usize>,
    warmup: usize,
}

fn summary(frames: &mut [f32]) -> String {
    frames.sort_unstable_by(f32::total_cmp);
    let mean = frames.iter().sum::<f32>() / frames.len() as f32;
    let p95 = frames[(frames.len() * 95).div_ceil(100) - 1];
    format!(
        "{} frames  {:.1} FPS  mean {:.2} ms  p95 {:.2} ms",
        frames.len(),
        1000. / mean,
        mean,
        p95
    )
}

impl Monitor {
    pub fn new() -> Self {
        let remaining = env::var("REBORN_BENCH_FRAMES")
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|v| (1..=100000).contains(v));
        Self {
            remaining,
            warmup: 30,
            summary: "Measuring frame times...".into(),
            visible: env::var_os("REBORN_DEBUG").is_some(),
            ..Default::default()
        }
    }
    pub fn frame(
        &mut self,
        game: Option<&reborn_core::Game>,
        selected: Option<usize>,
        zoom: f32,
        offset: Vec2,
    ) -> bool {
        if is_key_pressed(KeyCode::F3) {
            self.visible = !self.visible
        }
        if is_key_pressed(KeyCode::F4) {
            self.bounds = !self.bounds
        }
        if !self.visible && self.remaining.is_none() {
            self.frames.clear();
            return false;
        }
        let dt = get_frame_time() * 1000.;
        if self.warmup > 0 {
            self.warmup -= 1
        } else if dt.is_finite() && dt > 0. {
            self.frames.push(dt);
            let n = self.frames.len();
            if self.visible && self.remaining.is_some() && n.is_multiple_of(60) {
                self.summary = summary(&mut self.frames[n - 60..]);
            }
            if n == self.remaining.unwrap_or(60) {
                self.summary = summary(&mut self.frames);
                self.frames.clear();
                log(5, format_args!("{}", self.summary));
                if self.remaining.is_some() {
                    println!("{}", self.summary);
                    return true;
                }
            }
        }
        if self.visible {
            let entity = selected
                .and_then(|i| {
                    game?
                        .objects
                        .get(i)
                        .map(|o| format!("#{i} {}  ({}, {})", o.name, o.x, o.y))
                })
                .unwrap_or_else(|| "No selection".into());
            let count = game.map_or(0, |g| g.objects.len());
            let y = screen_height() - 95.;
            draw_rectangle(8., y, 550., 86., Color::from_rgba(0, 0, 0, 220));
            for (i, text) in [
                self.summary.clone(),
                format!(
                    "{count} objects  zoom {zoom:.2}  pan {:.0}, {:.0}",
                    offset.x, offset.y
                ),
                entity,
            ]
            .iter()
            .enumerate()
            {
                draw_text(text, 18., y + 23. + i as f32 * 25., 20., WHITE);
            }
        }
        false
    }
}
#[test]
fn frame_stats() {
    let mut samples = [10.; 20];
    samples[0] = 30.;
    assert_eq!(
        summary(&mut samples),
        "20 frames  90.9 FPS  mean 11.00 ms  p95 10.00 ms"
    );
}
