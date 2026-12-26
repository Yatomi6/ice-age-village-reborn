//! Local atlas handling. Never write the converted pixels back to the cache.
use macroquad::prelude::*;

pub(super) fn prepare(image: &mut Image, format: Option<u16>) {
    if format == Some(0x4444) {
        image.bytes = reborn_formats::font::magenta_key_to_alpha(std::mem::take(&mut image.bytes));
    }
}

#[cfg(test)]
#[test]
fn keyed_coverage_is_applied_once_only_to_4444() {
    let mut image = Image {
        bytes: vec![255, 0, 255, 255, 255, 85, 255, 255, 1, 2, 3, 255],
        width: 3,
        height: 1,
    };
    let original = image.bytes.clone();
    prepare(&mut image, None);
    prepare(&mut image, Some(0x8888));
    assert_eq!(image.bytes, original);
    prepare(&mut image, Some(0x4444));
    prepare(&mut image, Some(0x4444));
    assert_eq!(
        image.bytes,
        [255, 255, 255, 0, 255, 255, 255, 85, 1, 2, 3, 255]
    );
}
