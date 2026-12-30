#![cfg(test)]

use std::cell::RefCell;
use std::io::Write;
use std::sync::LazyLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use iced::advanced::widget::Tree;
use iced::futures::executor::block_on;
use iced::{Color, Element, Font, Pixels, Rectangle, Size, mouse};

const TEXT_SIZE: Pixels = Pixels(16.0);
const DECODE_WAIT: std::time::Duration = std::time::Duration::from_millis(400);
const PASSES: usize = 5;
const RGBA: usize = 4;
const STUCK: Duration = Duration::from_secs(120);

static PROGRESS: AtomicU64 = AtomicU64::new(0);

pub(crate) fn features(offered: wgpu::Features, compressed: bool) -> wgpu::Features {
    if compressed {
        offered & wgpu::Features::TEXTURE_COMPRESSION_BC
    } else {
        wgpu::Features::empty()
    }
}

pub(crate) fn adapter() -> Result<wgpu::Adapter, wgpu::RequestAdapterError> {
    static INSTANCE: LazyLock<wgpu::Instance> = LazyLock::new(|| {
        wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..wgpu::InstanceDescriptor::default()
        })
    });
    block_on(INSTANCE.request_adapter(&wgpu::RequestAdapterOptions::default()))
}

pub(crate) struct Gpu {
    pub adapter: wgpu::Adapter,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
}

pub(crate) static PLAIN: LazyLock<Gpu> = LazyLock::new(|| Gpu::open(false));
pub(crate) static COMPRESSED: LazyLock<Gpu> = LazyLock::new(|| Gpu::open(true));

impl Gpu {
    pub(crate) fn open(compressed: bool) -> Self {
        let adapter = adapter().expect("adapter");
        let descriptor = wgpu::DeviceDescriptor {
            required_features: features(adapter.features(), compressed),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..wgpu::DeviceDescriptor::default()
        };
        let (device, queue) = block_on(adapter.request_device(&descriptor)).expect("device");
        Self { adapter, device, queue }
    }
}

pub(crate) fn renderer(font: Font) -> iced_wgpu::Renderer {
    let compressed = crate::contracts::preview::compressed_thumbnails();
    let gpu = if compressed { &*COMPRESSED } else { &*PLAIN };
    let engine = iced_wgpu::Engine::new(
        &gpu.adapter,
        gpu.device.clone(),
        gpu.queue.clone(),
        wgpu::TextureFormat::Rgba8UnormSrgb,
        Some(iced_wgpu::graphics::Antialiasing::MSAAx4),
        iced_wgpu::graphics::Shell::headless(),
    );
    iced_wgpu::Renderer::new(engine, font, TEXT_SIZE)
}

pub(crate) fn capture<'a, Message>(
    screen: Size,
    font: Font,
    out: &str,
    view: impl Fn() -> Element<'a, Message>,
) {
    let pixels = render(screen, font, (PASSES, mouse::Cursor::Unavailable), Color::BLACK, view);
    save(screen, pixels, out);
}

pub(crate) fn film<'a, Message>(
    screen: Size,
    font: Font,
    out: &str,
    view: impl Fn() -> Element<'a, Message>,
) -> bool {
    let pixels = render(screen, font, (1, mouse::Cursor::Unavailable), Color::TRANSPARENT, view);
    let shown = drawn(&pixels);
    write(screen, pixels, out);
    shown
}

fn drawn(pixels: &[u8]) -> bool {
    pixels.chunks_exact(RGBA).any(|pixel| *pixel != pixels[..RGBA])
}

pub(crate) fn save(screen: Size, pixels: Vec<u8>, out: &str) {
    assert!(drawn(&pixels), "{out} is blank");
    write(screen, pixels, out);
}

fn write(screen: Size, pixels: Vec<u8>, out: &str) {
    ::image::RgbaImage::from_raw(screen.width as u32, screen.height as u32, pixels)
        .expect("frame")
        .save(out)
        .expect("png");
}

fn stalled(done: &Receiver<()>, progress: &AtomicU64, limit: Duration) -> bool {
    loop {
        let seen = progress.load(Ordering::Relaxed);
        if done.recv_timeout(limit) != Err(RecvTimeoutError::Timeout) {
            return false;
        }
        if progress.load(Ordering::Relaxed) == seen {
            return true;
        }
    }
}

fn watchdog() -> Sender<()> {
    let (armed, done) = channel();
    std::thread::spawn(move || {
        if stalled(&done, &PROGRESS, STUCK) {
            let reason = format!("headless: no render finished for {STUCK:?}, aborting\n");
            let _ = std::io::stderr().write_all(reason.as_bytes());
            std::process::abort();
        }
    });
    armed
}

pub(crate) fn render<'a, Message>(
    screen: Size,
    font: Font,
    (passes, cursor): (usize, mouse::Cursor),
    background: Color,
    view: impl Fn() -> Element<'a, Message>,
) -> Vec<u8> {
    let _armed = watchdog();
    let style = iced::advanced::renderer::Style { text_color: Color::WHITE };
    let physical = Size::new(screen.width as u32, screen.height as u32);
    let viewport = iced_wgpu::graphics::Viewport::with_physical_size(physical, 1.0);
    let _held = SHARED.with_borrow(Option::is_none).then(|| share(font));
    with_shared(font, |renderer| {
        let mut pixels = Vec::new();
        for pass in 0..passes {
            iced::advanced::Renderer::reset(renderer, Rectangle::with_size(screen));
            let mut ui = iced_runtime::UserInterface::build(
                view(),
                screen,
                iced_runtime::user_interface::Cache::default(),
                renderer,
            );
            let redraw = iced::Event::Window(iced::window::Event::RedrawRequested(
                std::time::Instant::now(),
            ));
            let _ = ui.update(
                &[redraw],
                cursor,
                renderer,
                &mut iced::advanced::clipboard::Null,
                &mut Vec::new(),
            );
            ui.draw(renderer, &iced::Theme::Dark, &style, cursor);
            pixels = renderer.screenshot(&viewport, background);
            PROGRESS.fetch_add(1, Ordering::Relaxed);
            if pass + 1 < passes {
                std::thread::sleep(DECODE_WAIT);
            }
        }
        pixels
    })
}

thread_local! {
    static SHARED: RefCell<Option<(Font, iced_wgpu::Renderer)>> = const { RefCell::new(None) };
}

pub(crate) struct Shared;

impl Drop for Shared {
    fn drop(&mut self) {
        SHARED.take();
    }
}

pub(crate) fn share(font: Font) -> Shared {
    SHARED.set(Some((font, renderer(font))));
    Shared
}

fn with_shared<T>(font: Font, run: impl FnOnce(&mut iced_wgpu::Renderer) -> T) -> T {
    SHARED.with_borrow_mut(|shared| {
        if shared.as_ref().is_none_or(|(kept, _)| *kept != font) {
            *shared = Some((font, renderer(font)));
        }
        let (_, renderer) = shared.as_mut().expect("shared renderer");
        let out = run(renderer);
        PROGRESS.fetch_add(1, Ordering::Relaxed);
        out
    })
}

pub(crate) fn operate<Message>(
    screen: Size,
    font: Font,
    view: Element<'_, Message>,
    operation: &mut dyn iced::advanced::widget::Operation,
) {
    with_shared(font, |renderer| {
        let mut ui = iced_runtime::UserInterface::build(
            view,
            screen,
            iced_runtime::user_interface::Cache::default(),
            renderer,
        );
        ui.operate(renderer, operation);
    });
}

pub(crate) fn laid_tree<Message>(screen: Size, font: Font, mut view: Element<'_, Message>) -> Tree {
    with_shared(font, |renderer| {
        let mut tree = Tree::new(view.as_widget());
        let limits = iced::advanced::layout::Limits::new(Size::ZERO, screen);
        let node = view.as_widget_mut().layout(&mut tree, renderer, &limits);
        let bounds = Rectangle::with_size(screen);
        if let Some(mut over) = view.as_widget_mut().overlay(
            &mut tree,
            iced::advanced::Layout::new(&node),
            renderer,
            &bounds,
            iced::Vector::ZERO,
        ) {
            over.as_overlay_mut().layout(renderer, screen);
        }
        tree
    })
}

#[derive(Default)]
pub(crate) struct Session {
    cache: Option<iced_runtime::user_interface::Cache>,
}

impl Session {
    fn run<Message, T>(
        &mut self,
        screen: Size,
        view: Element<'_, Message>,
        act: impl FnOnce(
            &mut iced_runtime::UserInterface<'_, Message, iced::Theme, iced::Renderer>,
            &mut iced_wgpu::Renderer,
        ) -> T,
    ) -> T {
        let cache = self.cache.take().unwrap_or_default();
        let (out, cache) = with_shared(crate::frontend::ui::UI_FONT, |renderer| {
            let mut ui = iced_runtime::UserInterface::build(view, screen, cache, renderer);
            let out = act(&mut ui, renderer);
            (out, ui.into_cache())
        });
        self.cache = Some(cache);
        out
    }

    pub(crate) fn probe<Message>(
        &mut self,
        screen: Size,
        view: Element<'_, Message>,
    ) -> Vec<crate::frontend::ui::probe::Probed> {
        self.run(screen, view, |ui, renderer| {
            let mut probe = crate::frontend::ui::probe::ControlProbe::default();
            ui.operate(renderer, &mut probe);
            probe.found()
        })
    }

    pub(crate) fn gesture<Message>(
        &mut self,
        screen: Size,
        view: Element<'_, Message>,
        steps: &[(iced::Point, iced::Event)],
    ) -> (Vec<Message>, Vec<iced::event::Status>) {
        self.drive(screen, view, steps, mouse::Cursor::Available)
    }

    pub(crate) fn blind_gesture<Message>(
        &mut self,
        screen: Size,
        view: Element<'_, Message>,
        steps: &[(iced::Point, iced::Event)],
    ) -> (Vec<Message>, Vec<iced::event::Status>) {
        self.drive(screen, view, steps, |_| mouse::Cursor::Unavailable)
    }

    fn drive<Message>(
        &mut self,
        screen: Size,
        view: Element<'_, Message>,
        steps: &[(iced::Point, iced::Event)],
        cursor: impl Fn(iced::Point) -> mouse::Cursor,
    ) -> (Vec<Message>, Vec<iced::event::Status>) {
        self.run(screen, view, |ui, renderer| {
            let mut messages = Vec::new();
            let mut statuses = Vec::new();
            for (at, event) in steps {
                let (_, status) = ui.update(
                    std::slice::from_ref(event),
                    cursor(*at),
                    renderer,
                    &mut iced::advanced::clipboard::Null,
                    &mut messages,
                );
                statuses.extend(status);
            }
            (messages, statuses)
        })
    }

    pub(crate) fn operate<Message>(
        &mut self,
        screen: Size,
        view: Element<'_, Message>,
        operation: &mut dyn iced::advanced::widget::Operation,
    ) {
        self.run(screen, view, |ui, renderer| ui.operate(renderer, operation));
    }
}

#[test]
fn slow_renders_survive() {
    const RENDERS: u32 = 6;
    const RENDER: Duration = Duration::from_millis(100);
    const LIMIT: Duration = Duration::from_millis(400);
    let progress = AtomicU64::new(0);
    let (armed, done) = channel();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for _ in 0..RENDERS {
                std::thread::sleep(RENDER);
                progress.fetch_add(1, Ordering::Relaxed);
            }
            drop(armed);
        });
        assert!(!stalled(&done, &progress, LIMIT), "aborted while rendering");
    });
}

#[test]
fn stuck_render_aborts() {
    const LIMIT: Duration = Duration::from_millis(20);
    let (_armed, done) = channel();
    assert!(stalled(&done, &AtomicU64::new(0), LIMIT));
}
