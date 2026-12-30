use futures_channel::mpsc::UnboundedSender;

use crate::infrastructure::runtime::Wake;

pub(crate) struct EffectSource {
    pub rgba: Vec<u8>,
    pub width: u32,
    pub height: u32,
    pub original: [u32; 2],
}

pub(crate) fn decode_effect_source(path: &str, cap: u32) -> Option<EffectSource> {
    let image = image::open(path).ok()?;
    let original = [image.width(), image.height()];
    let image = if image.width().max(image.height()) > cap {
        image.resize(cap, cap, image::imageops::FilterType::Triangle)
    } else {
        image
    };
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(EffectSource { rgba: rgba.into_raw(), width, height, original })
}

pub(crate) fn spawn_effect_source_decode(
    card: usize,
    source: String,
    cap: u32,
    sender: UnboundedSender<Wake>,
) {
    let _ = std::thread::Builder::new().name("effect-source".into()).spawn(move || {
        if let Some(decoded) = decode_effect_source(&source, cap) {
            let _ = sender.unbounded_send(Wake::EffectSrc {
                card,
                source,
                rgba: std::sync::Arc::new(decoded.rgba),
                w: decoded.width,
                h: decoded.height,
                original: decoded.original,
            });
        }
    });
}
