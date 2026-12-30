#![cfg(test)]

use super::{far_block_path, still_block_path};

#[test]
fn far_block_kinds() {
    assert_eq!(far_block_path("/c/skwd-wall-v2/thumbs/a.webp"), "/c/skwd-wall-v2/blocks/a.bc1");
    assert_eq!(
        far_block_path("/c/skwd-wall-v2/video-thumbs/clip.webp"),
        "/c/skwd-wall-v2/blocks/vid--clip.bc1"
    );
    assert_eq!(
        far_block_path("/c/skwd-wall-v2/we-thumbs/77.webp"),
        "/c/skwd-wall-v2/blocks/we--77.bc1"
    );
}

#[test]
fn still_block_kinds() {
    for (thumb, blocks) in [
        ("/c/thumbs/a.webp", "/c/blocks/a.bc7z"),
        ("/c/video-thumbs/a.webp", "/c/blocks/vid--a.bc7z"),
        ("/c/we-thumbs/7.webp", "/c/blocks/we--7.bc7z"),
    ] {
        assert_eq!(still_block_path(thumb), blocks);
    }
}
