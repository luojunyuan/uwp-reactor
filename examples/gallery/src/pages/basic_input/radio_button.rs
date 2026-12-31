use crate::controls::*;
use uwp_reactor::*;

pub struct RadioButtonPage([usize; 2]);

impl Component for RadioButtonPage {
    type Input = ();
    type Message = (usize, usize);

    fn create(_: &(), _: &ComponentContext<Self>) -> Self {
        Self([0, 1])
    }
    fn update(&mut self, (group, selected): Self::Message, _: &ComponentContext<Self>) {
        self.0[group] = selected;
    }
    fn view(&self, _: &(), context: &mut ViewContext<Self>) -> View {
        let group = |index: usize, name: &'static str, options: &[&'static str]| {
            let buttons = options
                .iter()
                .enumerate()
                .map(|(i, &label)| {
                    RadioButton::new()
                        .group_name(name)
                        .content(label)
                        .is_checked(self.0[index] == i)
                        .on_checked(context.callback(move |_| (index, i)))
                        .into()
                })
                .collect::<Vec<View>>();
            keyed(
                name,
                sample_card(
                    name,
                    StackPanel::new().spacing(8.0).children((
                        StackPanel::new().children(buttons),
                        TextBlock::new()
                            .text(format!("Selected: {}", options[self.0[index]]))
                            .opacity(0.7),
                    )),
                ),
            )
        };
        page_content(
            "RadioButton",
            "Select one option per group.",
            [
                group(0, "Pick one", &["Option A", "Option B", "Option C"]),
                group(
                    1,
                    "T-shirt size",
                    &["Small", "Medium", "Large", "Extra Large"],
                ),
            ],
        )
    }
}
