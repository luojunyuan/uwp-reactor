#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum WindowTheme {
    #[default]
    System,
    Light,
    Dark,
}

/// Active light or dark color scheme for a window.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ColorScheme {
    #[default]
    Light,
    Dark,
}

/// Current window client size in device-independent pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindowSize {
    pub width: f64,
    pub height: f64,
}

/// Preferred minimum window dimensions in device-independent pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WindowConstraints {
    pub min_width: Option<f64>,
    pub min_height: Option<f64>,
}

impl WindowConstraints {
    fn validate(self) {
        for value in [self.min_width, self.min_height].into_iter().flatten() {
            assert!(
                value.is_finite() && value > 0.0,
                "window constraints must be finite and positive"
            );
        }
    }
}

/// Window theme and preferred dimensions declared by a component.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowVisuals {
    #[cfg(feature = "winui2")]
    pub(crate) backdrop_material: bool,
    pub(crate) client_size: Option<(f64, f64)>,
    pub(crate) constraints: Option<WindowConstraints>,
    pub(crate) theme: WindowTheme,
}

impl WindowVisuals {
    pub fn new() -> Self {
        Self::default()
    }

    /// Use WinUI 2 BackdropMaterial on a native Page behind the root view.
    /// Leave the root background transparent to see the system material.
    #[cfg(feature = "winui2")]
    pub fn backdrop_material(mut self, enabled: bool) -> Self {
        self.backdrop_material = enabled;
        self
    }

    /// Requests the native client-area size in DIPs, subject to UWP view management.
    pub fn client_size(mut self, width: f64, height: f64) -> Self {
        validate_window_size(width, height);
        self.client_size = Some((width, height));
        self
    }

    pub fn constraints(mut self, constraints: WindowConstraints) -> Self {
        constraints.validate();
        self.constraints = Some(constraints);
        self
    }

    pub fn theme(mut self, theme: WindowTheme) -> Self {
        self.theme = theme;
        self
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WindowPolicy {
    pub(crate) title: Option<String>,
    pub(crate) theme: WindowTheme,
    pub(crate) client_size: Option<(f64, f64)>,
    pub(crate) minimum_client_size: Option<(f64, f64)>,
}

impl WindowPolicy {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn theme(mut self, theme: WindowTheme) -> Self {
        self.theme = theme;
        self
    }

    /// Requests the native client-area size in DIPs, subject to UWP view management.
    pub fn client_size(mut self, width: f64, height: f64) -> Self {
        validate_window_size(width, height);
        self.client_size = Some((width, height));
        self
    }

    pub fn minimum_client_size(mut self, width: f64, height: f64) -> Self {
        validate_window_size(width, height);
        self.minimum_client_size = Some((width, height));
        self
    }
}

fn validate_window_size(width: f64, height: f64) {
    assert!(
        width.is_finite() && width > 0.0 && height.is_finite() && height > 0.0,
        "window size must be finite and positive"
    );
}
