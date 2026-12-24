pub mod svg;
pub mod raster;
#[cfg(target_arch = "wasm32")]
pub mod canvas2d;

pub use svg::*;
pub use raster::*;
#[cfg(target_arch = "wasm32")]
pub use canvas2d::*;

use mypub_layout::SmartGuide;
use mypub_model::{ObjectId, Rect};

/// Interactive overlay state passed to the live viewport renderer.
#[derive(Debug, Clone, Default)]
pub struct RenderOverlay {
    pub active_page_index: usize,
    pub selected_ids: Vec<ObjectId>,
    pub editing_text_id: Option<ObjectId>,
    pub linking_from_id: Option<ObjectId>,
    pub marquee_rect: Option<Rect>,
    pub smart_guides: Vec<SmartGuide>,
    pub pan_x_px: f64,
    pub pan_y_px: f64,
    pub screen_dpi: f64,
}
