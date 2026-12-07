//! The ArtCraft mark and wordmarks, drawn from the SVGs in `docs/brand/` exactly as shipped (AGENTS.md §1.2: the
//! logos are used unmodified). The pictures come from the framework's SVG source, which bounds the decode and draws
//! nothing for bytes it cannot read.

#[cfg(not(feature = "unbranded"))]
use craft::ui::contract::Show as _;
#[cfg(not(feature = "unbranded"))]
use craft::ui::display::Picture;
use craft::ui::display::PictureSize;

#[cfg(not(feature = "unbranded"))]
const MARK: &[u8] = include_bytes!("../../../docs/brand/artcraft-mark.svg");

/// The square ArtCraft mark at `size`. An unbranded build carries no mark and draws nothing.
#[cfg(not(feature = "unbranded"))]
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::svg("ArtCraft".to_string(), MARK).extent(size).show(ui);
}

/// An unbranded build carries no ArtCraft mark (docs/brand/LICENSE-brand.txt): nothing is drawn.
#[cfg(feature = "unbranded")]
pub(crate) fn mark(_ui: &mut egui::Ui, _size: PictureSize) {}
