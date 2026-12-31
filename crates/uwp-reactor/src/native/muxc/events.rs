use super::*;

type UpdateCallback = Box<dyn Fn(Option<&EventValue>)>;

/// A native registration lives for the control's lifetime. Its Reactor callback
/// can be replaced or removed independently, just like the system controls.
pub(super) struct Subscription {
    id: EventId,
    update: UpdateCallback,
    _revoker: GeneratedRevoker,
}

struct Listener<T> {
    object: ObjectId,
    id: EventId,
    queue: Rc<NativeEventQueue>,
    event: Rc<RefCell<NativeValueEvent<T>>>,
}

impl<T: EventArg> Listener<T> {
    fn send(&self, observation: Option<Observation>, value: T::Native) {
        if self.queue.reports(self.object, self.id) {
            WinUiAdapter::dispatch(
                &self.event,
                &self.queue,
                self.object,
                self.id,
                observation,
                value,
            );
        }
    }

    fn changed(&self, id: PropertyId, value: PropertyValue, payload: T::Native) {
        self.send(
            Some(Observation::SetProperty {
                object: self.object,
                property: Property { id, value },
            }),
            payload,
        );
    }
}

impl Listener<Option<usize>> {
    fn index(&self, index: i32) {
        let value = usize::try_from(index).ok();
        self.changed(
            PropertyId::SelectedIndex,
            PropertyValue::SelectionIndex(value),
            value,
        );
    }
}

fn property_changed(
    element: &native::UIElement,
    property: native::DependencyProperty,
    callback: impl Fn() + 'static,
) -> windows_core::Result<GeneratedRevoker> {
    let object = element.cast::<native::DependencyObject>()?;
    let handler =
        native::DependencyPropertyChangedCallback::new(local::handler(move |_, _| callback()));
    let token = object
        .cast::<native::IDependencyObject2>()?
        .RegisterPropertyChangedCallback(&property, &handler)?;
    Ok(GeneratedRevoker::Property(PropertyChangedRevoker {
        object,
        property,
        token,
    }))
}

fn number(value: f64) -> Option<f64> {
    (!value.is_nan()).then_some(value)
}

impl Control {
    pub(in crate::native::xaml) fn read_observed(
        &self,
        event: EventId,
    ) -> Result<Property, WinUiError> {
        let (id, value) = match (self.kind, event) {
            (Kind::NumberBox, EventId::ValueChanged) => (
                PropertyId::Value,
                PropertyValue::OptionalF64(number(
                    self.element.cast::<mux::INumberBox>()?.Value()?,
                )),
            ),
            (Kind::Expander, EventId::IsExpandedChanged) => (
                PropertyId::IsExpanded,
                PropertyValue::Bool(self.element.cast::<mux::IExpander>()?.IsExpanded()?),
            ),
            (Kind::NavigationView, EventId::IsPaneOpenChanged) => (
                PropertyId::IsPaneOpen,
                PropertyValue::Bool(self.element.cast::<mux::INavigationView>()?.IsPaneOpen()?),
            ),
            (Kind::RadioButtons | Kind::TabView | Kind::PipsPager, EventId::SelectionChanged) => {
                let index = match self.kind {
                    Kind::RadioButtons => {
                        self.element.cast::<mux::IRadioButtons>()?.SelectedIndex()?
                    }
                    Kind::PipsPager => self
                        .element
                        .cast::<mux::IPipsPager>()?
                        .SelectedPageIndex()?,
                    _ => self.element.cast::<mux::ITabView>()?.SelectedIndex()?,
                };
                (
                    PropertyId::SelectedIndex,
                    PropertyValue::SelectionIndex(usize::try_from(index).ok()),
                )
            }
            _ => unreachable!("unrecognized controlled WinUI event"),
        };
        Ok(Property { id, value })
    }

    pub(in crate::native::xaml) fn set_events(
        &self,
        object: ObjectId,
        set: &[Event],
        clear: &[EventId],
    ) -> Result<(), WinUiError> {
        for (id, value) in clear
            .iter()
            .map(|id| (*id, None))
            .chain(set.iter().map(|event| (event.id, Some(&event.value))))
        {
            let subscription = self
                .subscriptions
                .iter()
                .find(|subscription| subscription.id == id)
                .ok_or(WinUiError::InvalidEvent(object, id))?;
            (subscription.update)(value);
        }
        Ok(())
    }

    pub(super) fn subscribe(
        &mut self,
        object: ObjectId,
        queue: &Rc<NativeEventQueue>,
    ) -> windows_core::Result<()> {
        macro_rules! listen {
            ($id:ident, $variant:ident, $listener:ident, $register:expr) => {{
                let event = Rc::new(RefCell::new(NativeValueEvent::default()));
                let $listener = Listener {
                    object,
                    id: EventId::$id,
                    queue: Rc::clone(queue),
                    event: Rc::clone(&event),
                };
                let revoker = $register;
                self.subscriptions.push(Subscription {
                    id: EventId::$id,
                    update: Box::new(move |value| {
                        event.borrow_mut().set(match value {
                            Some(EventValue::$variant(callback)) => Some(callback.clone()),
                            None => None,
                            _ => unreachable!("validated WinUI callback"),
                        });
                    }),
                    _revoker: revoker,
                });
            }};
        }
        macro_rules! on {
            ($control:expr, $id:ident, $variant:ident, $listener:ident, $handler:expr) => {
                listen!(
                    $id,
                    $variant,
                    $listener,
                    GeneratedRevoker::Event($control.$id($handler)?)
                )
            };
        }

        let element = &self.element;
        match self.kind {
            Kind::NumberBox => {
                let editor = element.cast::<mux::INumberBox>()?;
                on!(
                    editor,
                    ValueChanged,
                    OptionalF64,
                    listener,
                    local::handler::<_, mux::NumberBoxValueChangedEventArgs, _>(move |_, args| {
                        let value = number(args.unwrap().NewValue().unwrap());
                        listener.changed(
                            PropertyId::Value,
                            PropertyValue::OptionalF64(value),
                            value,
                        );
                    })
                );
            }
            Kind::Expander => {
                let expander = element.cast::<mux::IExpander>()?;
                listen!(
                    IsExpandedChanged,
                    Bool,
                    listener,
                    property_changed(element, mux::Expander::IsExpandedProperty()?, move || {
                        let value = expander.IsExpanded().unwrap();
                        listener.changed(PropertyId::IsExpanded, PropertyValue::Bool(value), value);
                    })?
                );
            }
            Kind::NavigationView => {
                let nav = element.cast::<mux::INavigationView>()?;
                let pane = nav.clone();
                listen!(
                    IsPaneOpenChanged,
                    Bool,
                    listener,
                    property_changed(
                        element,
                        mux::NavigationView::IsPaneOpenProperty()?,
                        move || {
                            let value = pane.IsPaneOpen().unwrap();
                            listener.changed(
                                PropertyId::IsPaneOpen,
                                PropertyValue::Bool(value),
                                value,
                            );
                        }
                    )?
                );
                let selection = nav.clone();
                on!(
                    nav,
                    SelectionChanged,
                    Selection,
                    listener,
                    local::handler(move |_, _| {
                        WinUiAdapter::handle_selection_changed(
                            &listener.event,
                            &listener.queue,
                            object,
                            listener.id,
                            selection.SelectedItem(),
                            PropertyId::Tag,
                        );
                    })
                );
                on!(
                    nav,
                    DisplayModeChanged,
                    NavigationViewDisplayMode,
                    listener,
                    local::handler::<_, mux::NavigationViewDisplayModeChangedEventArgs, _>(
                        move |_, args| {
                            let mode = match args.unwrap().DisplayMode().unwrap() {
                                mux::NavigationViewDisplayMode::Minimal => {
                                    NavigationViewDisplayMode::Minimal
                                }
                                mux::NavigationViewDisplayMode::Compact => {
                                    NavigationViewDisplayMode::Compact
                                }
                                mux::NavigationViewDisplayMode::Expanded => {
                                    NavigationViewDisplayMode::Expanded
                                }
                                _ => return,
                            };
                            listener.send(None, mode);
                        }
                    )
                );
            }
            Kind::InfoBar => {
                let bar = element.cast::<mux::IInfoBar>()?;
                on!(
                    bar,
                    Closed,
                    Unit,
                    listener,
                    local::handler::<_, mux::InfoBarClosedEventArgs, _>(move |_, args| {
                        if args.unwrap().Reason().unwrap() != mux::InfoBarCloseReason::Programmatic
                        {
                            listener.changed(PropertyId::IsOpen, PropertyValue::Bool(false), ());
                        }
                    })
                );
            }
            Kind::PipsPager => {
                let pager = element.cast::<mux::IPipsPager>()?;
                listen!(
                    SelectionChanged,
                    SelectionIndex,
                    listener,
                    property_changed(
                        element,
                        mux::PipsPager::SelectedPageIndexProperty()?,
                        move || {
                            listener.index(pager.SelectedPageIndex().unwrap());
                        }
                    )?
                );
            }
            Kind::RadioButtons => {
                let group = element.cast::<mux::IRadioButtons>()?;
                let selection = group.clone();
                on!(
                    group,
                    SelectionChanged,
                    SelectionIndex,
                    listener,
                    local::handler(move |_, _| {
                        listener.index(selection.SelectedIndex().unwrap());
                    })
                );
            }
            Kind::BreadcrumbBar => {
                let bar = element.cast::<mux::IBreadcrumbBar>()?;
                on!(
                    bar,
                    ItemClicked,
                    String,
                    listener,
                    local::handler::<_, mux::BreadcrumbBarItemClickedEventArgs, _>(
                        move |_, args| {
                            if let Ok(text) = args
                                .unwrap()
                                .Item()
                                .and_then(|item| {
                                    item.cast::<windows_reference::IReference<HSTRING>>()
                                })
                                .and_then(|text| text.Value())
                            {
                                listener.send(None, Rc::from(text.to_string_lossy()));
                            }
                        }
                    )
                );
            }
            Kind::TabView => {
                let tabs = element.cast::<mux::ITabView>()?;
                let selection = tabs.clone();
                on!(
                    tabs,
                    SelectionChanged,
                    SelectionIndex,
                    listener,
                    local::handler(move |_, _| {
                        listener.index(selection.SelectedIndex().unwrap());
                    })
                );
                on!(
                    tabs,
                    AddTabButtonClick,
                    Unit,
                    listener,
                    local::handler(move |_, _| {
                        listener.send(None, ());
                    })
                );
                on!(
                    tabs,
                    TabCloseRequested,
                    Key,
                    listener,
                    local::handler::<_, mux::TabViewTabCloseRequestedEventArgs, _>(
                        move |_, args| {
                            let tab: IInspectable = args.unwrap().Tab().unwrap().into();
                            if let Some(item) = listener.queue.item_object(object, &tab) {
                                listener.send(None, item);
                            }
                        }
                    )
                );
                on!(
                    tabs,
                    TabItemsChanged,
                    Keys,
                    listener,
                    local::handler(move |_, _| {
                        // Read the final order during the queue drain. A native drag can
                        // remove and insert a tab in separate notifications.
                        listener.send(
                            Some(Observation::Reorder {
                                object,
                                relation: RelationId::TabItems,
                                children: Vec::new(),
                            }),
                            Vec::new(),
                        );
                    })
                );
            }
            Kind::TeachingTip => {
                let tip = element.cast::<mux::ITeachingTip>()?;
                let state = tip.clone();
                let changes = Rc::clone(queue);
                let revoker =
                    property_changed(element, mux::TeachingTip::IsOpenProperty()?, move || {
                        changes.queue(
                            Some(Observation::SetProperty {
                                object,
                                property: Property {
                                    id: PropertyId::IsOpen,
                                    value: PropertyValue::Bool(state.IsOpen().unwrap()),
                                },
                            }),
                            None,
                        );
                    })?;
                self.open_changed = Some(revoker);
                on!(
                    tip,
                    ActionButtonClick,
                    Unit,
                    listener,
                    local::handler(move |_, _| {
                        listener.send(None, ());
                    })
                );
                on!(
                    tip,
                    Closed,
                    Unit,
                    listener,
                    local::handler::<_, mux::TeachingTipClosedEventArgs, _>(move |_, args| {
                        if args.unwrap().Reason().unwrap()
                            != mux::TeachingTipCloseReason::Programmatic
                        {
                            listener.send(None, ());
                        }
                    })
                );
            }
            _ => {}
        }
        Ok(())
    }
}
