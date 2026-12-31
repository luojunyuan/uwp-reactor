use crate::controls::*;
use uwp_reactor::*;

pub fn materials_page() -> View {
    let sample = |label: &'static str, brush| {
        keyed(
            label,
            sample_card(
                label,
                Border::new()
                    .background(brush)
                    .height(80.0)
                    .corner_radius(4.0),
            ),
        )
    };
    page_content(
        "Materials",
        "System brushes in the current theme.",
        [
            sample("Background", ThemeBrush::SolidBackground),
            sample("Accent", ThemeBrush::Accent),
        ],
    )
}
