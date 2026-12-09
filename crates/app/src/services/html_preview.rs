use anyrender::{render_to_buffer, AntiAliasing, PaintScene as _};
use anyrender_vello_cpu::VelloCpuImageRenderer;
use blitz_dom::{util::Color, DocumentConfig};
use blitz_html::HtmlDocument;
use blitz_traits::shell::{ColorScheme, Viewport};
use gpui_kit::{Image, ImageFormat, Pixels, Size};
use peniko::{kurbo::Rect, Fill};
use std::sync::Arc;

const MAX_HTML_BYTES: usize = 2 * 1024 * 1024;
const DOCUMENT_HEIGHT_LIMIT: u32 = 2048;
const RASTER_WIDTH_LIMIT: u32 = 2400;
const RASTER_HEIGHT_LIMIT: u32 = 3200;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HtmlPreviewViewport {
    width: u32,
    height: u32,
    scale_factor: f32,
}

impl HtmlPreviewViewport {
    pub(crate) fn new(size: Size<Pixels>, scale_factor: f32) -> Option<Self> {
        let width = f32::from(size.width).round() as u32;
        let height = f32::from(size.height).round() as u32;
        (width > 0 && height > 0).then_some(Self {
            width,
            height,
            scale_factor,
        })
    }
}

pub(crate) struct HtmlPreviewImage {
    pub image: Arc<Image>,
    pub width: u32,
    pub height: u32,
    pub clipped: bool,
}

pub(crate) fn render_html_preview(
    body: &[u8],
    viewport: HtmlPreviewViewport,
) -> anyhow::Result<HtmlPreviewImage> {
    anyhow::ensure!(!body.is_empty(), "The HTML response body is empty.");
    anyhow::ensure!(
        body.len() <= MAX_HTML_BYTES,
        "The HTML response exceeds the 2 MiB preview limit."
    );

    let viewport_scale = viewport.scale_factor.max(1.0);
    let physical_pixels =
        |logical: u32, scale: f32| ((logical as f32 * scale).round() as u32).max(1);
    let html = String::from_utf8_lossy(body);
    let mut document = HtmlDocument::from_html(
        &html,
        DocumentConfig {
            viewport: Some(Viewport::new(
                physical_pixels(viewport.width, viewport_scale),
                physical_pixels(viewport.height, viewport_scale),
                viewport_scale,
                ColorScheme::Light,
            )),
            // Blitz defaults to no-op resource and navigation providers.
            ..Default::default()
        },
    );
    document.resolve(0.0);
    let layout = document.root_element().final_layout();
    let document_height = layout
        .size
        .height
        .max(layout.scrollable_overflow_rect.bottom())
        .ceil() as u32;
    // Cover at least the visible viewport. Lower bitmap density for large
    // captures while preserving the viewport used for CSS layout.
    let height_limit = viewport.height.max(DOCUMENT_HEIGHT_LIMIT);
    let capture_height = document_height.clamp(viewport.height, height_limit);
    let scale = viewport_scale
        .min(RASTER_WIDTH_LIMIT as f32 / viewport.width as f32)
        .min(RASTER_HEIGHT_LIMIT as f32 / capture_height as f32);
    let width = physical_pixels(viewport.width, scale);
    let height = physical_pixels(capture_height, scale);
    let clipped = document_height > height_limit;

    let rgba = render_to_buffer::<VelloCpuImageRenderer, _>(
        |scene| {
            scene.fill(
                Fill::NonZero,
                Default::default(),
                Color::WHITE,
                Default::default(),
                &Rect::new(0.0, 0.0, f64::from(width), f64::from(height)),
                AntiAliasing::Enabled,
            );
            blitz_paint::paint_scene(
                scene,
                document.as_mut(),
                f64::from(scale),
                width,
                height,
                0,
                0,
            );
        },
        width,
        height,
    );
    let mut png = Vec::new();
    let mut encoder = png::Encoder::new(&mut png, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(&rgba)?;
    Ok(HtmlPreviewImage {
        image: Arc::new(Image::from_bytes(ImageFormat::Png, png)),
        width,
        height,
        clipped,
    })
}
