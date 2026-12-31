use crate::controls::*;
use uwp_reactor::*;

pub struct ProgressRingPage(bool);

impl Component for ProgressRingPage {
    type Input = ();
    type Message = bool;

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self(true)
    }
    fn update(&mut self, active: bool, _: &ComponentContext<Self>) {
        self.0 = active;
    }

    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        page_content(
            "ProgressRing",
            "Activity without a known completion time.",
            [keyed(
                "active",
                sample_card(
                    "Indeterminate progress",
                    StackPanel::new().spacing(16.0).children((
                        ProgressRing::new()
                            .width(48.0)
                            .height(48.0)
                            .is_active(self.0),
                        ToggleSwitch::new()
                            .header("Active")
                            .is_on(self.0)
                            .on_toggled(context.forward()),
                    )),
                ),
            )],
        )
    }
}
