use super::*;
/// Advanced native window handle.
///
/// Clones share the native window but not the `Closed` registration. The registration belongs to
/// the handle passed to [`NativeWindow::set_closed`] and is revoked when that handle is dropped or
/// registers a replacement.
pub struct NativeWindow {
    state: Rc<NativeWindowState>,
    actual_theme_changed: Option<windows_core::EventRevoker>,
    closed: Option<windows_core::EventRevoker>,
    published_title: Option<String>,
    published_visuals: bool,
    size_changed: Option<windows_core::EventRevoker>,

    visuals: WindowVisuals,
}

pub(super) struct NativeWindowState {
    window: native::Window,
    root_element: native::FrameworkElement,
    surface: native::Border,
    #[cfg(feature = "winui2")]
    backdrop_page: RefCell<Option<native::Page>>,
    closed: Cell<bool>,
}

impl Clone for NativeWindow {
    fn clone(&self) -> Self {
        Self {
            state: Rc::clone(&self.state),
            actual_theme_changed: None,
            closed: None,
            published_title: self.published_title.clone(),
            published_visuals: self.published_visuals,
            size_changed: None,

            visuals: self.visuals.clone(),
        }
    }
}

impl NativeWindow {
    pub(crate) fn apply_publication(
        &mut self,
        title: Option<&str>,
        visuals: Option<&WindowVisuals>,
        initial: bool,
    ) -> Result<(), WinUiError> {
        if self.published_title.as_deref() != title {
            native::ApplicationView::GetForCurrentView()?.SetTitle(title.unwrap_or_default())?;
            self.published_title = title.map(str::to_owned);
        }
        if let Some(visuals) = visuals {
            self.apply_visuals(visuals, initial)?;
            self.published_visuals = true;
        } else if self.published_visuals {
            self.apply_visuals(&WindowVisuals::default(), false)?;
            self.published_visuals = false;
        }
        Ok(())
    }

    fn apply_visuals(&mut self, visuals: &WindowVisuals, initial: bool) -> Result<(), WinUiError> {
        #[cfg(feature = "winui2")]
        if self.visuals.backdrop_material != visuals.backdrop_material {
            use native::Microsoft::UI::Xaml::Controls::BackdropMaterial;
            // The attached property requires a Control. Only insert a Page
            // when requested, then keep the subtree mounted on theme changes.
            let mut host = self.state.backdrop_page.borrow_mut();
            if host.is_none() {
                let page = native::Page::new()?;
                let content = page.cast::<native::IUserControl>()?;
                self.state.surface.SetChild(None::<&native::UIElement>)?;
                content.SetContent(&self.state.root_element.cast::<native::UIElement>()?)?;
                self.state.surface.SetChild(&page)?;
                *host = Some(page);
            }
            BackdropMaterial::SetApplyToRootOrPageBackground(
                &host.as_ref().unwrap().cast::<native::Control>()?,
                visuals.backdrop_material,
            )?;
        }
        self.state
            .surface
            .cast::<native::FrameworkElement>()?
            .cast::<native::IFrameworkElement2>()?
            .SetRequestedTheme(match visuals.theme {
                WindowTheme::System => native::ElementTheme::Default,
                WindowTheme::Light => native::ElementTheme::Light,
                WindowTheme::Dark => native::ElementTheme::Dark,
            })?;
        let view = native::ApplicationView::GetForCurrentView()?;
        if self.visuals.constraints != visuals.constraints
            || (initial && visuals.constraints.is_some())
        {
            let limits = visuals.constraints.unwrap_or_default();
            view.cast::<native::IApplicationView3>()?
                .SetPreferredMinSize(native::Size {
                    width: limits.min_width.unwrap_or_default() as f32,
                    height: limits.min_height.unwrap_or_default() as f32,
                })?;
        }
        if (initial || self.visuals.client_size != visuals.client_size)
            && let Some((width, height)) = visuals.client_size
        {
            view.cast::<native::IApplicationView3>()?
                .TryResizeView(native::Size {
                    width: width as f32,
                    height: height as f32,
                })?;
        }
        self.visuals = visuals.clone();
        Ok(())
    }

    pub(crate) fn set_size_observer(
        &mut self,
        observer: Option<Rc<dyn Fn(WindowSize)>>,
    ) -> Result<(), WinUiError> {
        self.size_changed = observer
            .map(|observer| {
                self.state.root_element.SizeChanged(local::handler::<
                    _,
                    native::SizeChangedEventArgs,
                    _,
                >(move |_, args| {
                    if let Some(size) = args.as_ref().and_then(|args| args.NewSize().ok()) {
                        observer(WindowSize {
                            width: size.width as f64,
                            height: size.height as f64,
                        });
                    }
                }))
            })
            .transpose()?;
        Ok(())
    }
    pub(crate) fn set_color_scheme_observer(
        &mut self,
        observer: Option<Rc<dyn Fn(ColorScheme)>>,
    ) -> Result<(), WinUiError> {
        self.actual_theme_changed = None;
        self.actual_theme_changed = observer
            .map(|observer| {
                let initial = match self
                    .state
                    .root_element
                    .cast::<native::IFrameworkElement6>()?
                    .ActualTheme()?
                {
                    native::ElementTheme::Dark => ColorScheme::Dark,
                    _ => ColorScheme::Light,
                };
                let last = Cell::new(initial);
                observer(initial);
                self.state
                    .root_element
                    .cast::<native::IFrameworkElement6>()?
                    .ActualThemeChanged(local::handler::<native::FrameworkElement, _, _>(
                        move |sender, _| {
                            let Some(sender) = sender.as_ref() else {
                                return;
                            };
                            let scheme = match sender
                                .cast::<native::IFrameworkElement6>()
                                .and_then(|v| v.ActualTheme())
                                .unwrap_or_default()
                            {
                                native::ElementTheme::Dark => ColorScheme::Dark,
                                _ => ColorScheme::Light,
                            };
                            if last.replace(scheme) != scheme {
                                observer(scheme);
                            }
                        },
                    ))
            })
            .transpose()?;

        Ok(())
    }

    pub fn activate(&self) -> Result<(), WinUiError> {
        self.state.window.Activate().map_err(Into::into)
    }
    pub(crate) fn restore_and_activate(&self) -> Result<(), WinUiError> {
        self.activate()
    }

    pub fn set_closed(&mut self, callback: impl Fn() + 'static) -> Result<(), WinUiError> {
        let state = Rc::downgrade(&self.state);
        self.closed = Some(self.state.window.Closed(local::handler(move |_, _| {
            if let Some(state) = state.upgrade() {
                state.closed.set(true);
            }
            callback();
        }))?);
        Ok(())
    }
}

impl WinUiAdapter {
    pub fn create_window_with_policy(
        &self,
        root_object: ObjectId,
        policy: &WindowPolicy,
    ) -> Result<NativeWindow, WinUiError> {
        // Each UWP application view has its own UI thread and one current Window.
        let window = native::Window::Current()?;
        let mut windows = self.windows.borrow_mut();
        windows.retain(|state| state.upgrade().is_some_and(|s| !s.closed.get()));
        if !windows.is_empty() {
            return Err(WinUiError::DuplicateWindowRoot(root_object));
        }
        let root = self.ui_element(root_object)?;
        let surface = native::Border::new()?;
        surface.SetChild(&root)?;
        window.SetContent(&surface)?;
        let state = Rc::new(NativeWindowState {
            window,
            root_element: root.cast()?,
            surface,
            #[cfg(feature = "winui2")]
            backdrop_page: RefCell::new(None),
            closed: Cell::new(false),
        });
        windows.push(Rc::downgrade(&state));
        drop(windows);
        let mut handle = NativeWindow {
            state,
            actual_theme_changed: None,
            closed: None,
            published_title: None,
            published_visuals: false,
            size_changed: None,
            visuals: WindowVisuals::default(),
        };
        if let Some(title) = &policy.title {
            native::ApplicationView::GetForCurrentView()?.SetTitle(title)?;
        }
        handle.apply_visuals(
            &WindowVisuals {
                #[cfg(feature = "winui2")]
                backdrop_material: false,
                client_size: policy.client_size,
                constraints: policy
                    .minimum_client_size
                    .map(|(width, height)| WindowConstraints {
                        min_width: Some(width),
                        min_height: Some(height),
                    }),
                theme: policy.theme,
            },
            true,
        )?;
        Ok(handle)
    }
}
