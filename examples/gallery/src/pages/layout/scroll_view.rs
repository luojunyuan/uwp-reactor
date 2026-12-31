use crate::controls::*;
use uwp_reactor::*;

pub struct ScrollViewPage;
impl Component for ScrollViewPage {
    type Input = ();
    type Message = ();
    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self
    }
    fn update(&mut self, _: (), _: &ComponentContext<Self>) {}
    fn view(&self, _: &(), _: &mut ViewContext<Self>) -> View {
        let rows = (1..=50)
            .map(|i| {
                TextBlock::new()
                    .text(format!("Row {i}"))
                    .font_size(18.0)
                    .into()
            })
            .collect::<Vec<View>>();
        page_content(
            "ScrollViewer",
            "Scroll through content in a fixed viewport.",
            [keyed(
                "vertical",
                sample_card(
                    "Vertical scrolling",
                    ScrollViewer::new()
                        .height(220.0)
                        .vertical_scroll_bar_visibility(ScrollBarVisibility::Visible)
                        .content(StackPanel::new().spacing(8.0).children(rows)),
                ),
            )],
        )
    }
}
