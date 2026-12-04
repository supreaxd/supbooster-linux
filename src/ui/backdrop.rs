use eframe::egui::{self, Context, Rect};
use crate::data::CustomThemeColors;

#[derive(Clone, Copy, PartialEq)]
pub struct SidebarLensReport {
    pub key: u64,
    pub rect: Rect,
    pub clip: Rect,
}

const SIDEBAR_LENS_ID: &str = "hyperglass_sidebar_lens";

/// Records the active sidebar item rect. The Windows build used this to drive
/// a DirectComposition lens; the Linux build keeps the report so the UI code
/// stays shared, but renders a normal opaque theme instead.
pub fn report_sidebar_lens(ctx: &Context, key: u64, rect: Rect, clip: Rect) {
    ctx.data_mut(|d| {
        d.insert_temp(
            egui::Id::new(SIDEBAR_LENS_ID),
            Some(SidebarLensReport { key, rect, clip }),
        );
    });
}

/// Clears any recorded sidebar lens for the current frame.
pub fn clear_sidebar_lens_report(ctx: &Context) {
    ctx.data_mut(|d| {
        d.insert_temp::<Option<SidebarLensReport>>(egui::Id::new(SIDEBAR_LENS_ID), None);
    });
}

/// Placeholder for the Windows DirectComposition/D3D11 glass backdrop.
///
/// Linux window transparency depends on the compositor and the D3D11 engine is
/// Windows-only, so HyperGlass falls back to the solid surface color supplied
/// by `App::clear_color`.
pub struct DesktopBackdrop;

impl DesktopBackdrop {
    pub fn new() -> Self {
        Self
    }

    pub fn release(&mut self) {}

    pub fn draw(&mut self, _ctx: &Context, _hwnd_opt: Option<isize>, _colors: &CustomThemeColors) {}

    pub fn destroy_glass_host(&mut self) {}
}
