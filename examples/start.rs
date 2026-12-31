use uwp_reactor::{App, Component};

#[cfg(feature = "winui2")]
pub fn resources() -> uwp_reactor::muxc::ControlsResourcesVersion {
    use uwp_reactor::muxc::ControlsResourcesVersion::*;
    match option_env!("UWP_REACTOR_SAMPLE_RESOURCES") {
        Some(version) if version.eq_ignore_ascii_case("Version1") => Version1,
        Some(version) if version.eq_ignore_ascii_case("Version2") => Version2,
        _ => System,
    }
}

pub fn run<C: Component<Input = ()>>() {
    #[cfg(feature = "winui2")]
    App::with_resources(resources())
        .run_component::<C>(())
        .unwrap();
    #[cfg(not(feature = "winui2"))]
    App::run_component::<C>(()).unwrap();
}
