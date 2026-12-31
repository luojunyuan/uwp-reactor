use super::*;
use bindings::Application;
use bindings::*;

mod application;

thread_local! {
    static SECONDARY_VIEW: Cell<bool> = const { Cell::new(false) };
    static HOST: RefCell<Option<Box<dyn Any>>> = const { RefCell::new(None) };
    static UI_CALLBACKS: RefCell<HashMap<u64, Rc<dyn Fn()>>> = RefCell::new(HashMap::new());
    static UI_TIMERS: RefCell<HashMap<u64, DispatcherTimerState>> = RefCell::new(HashMap::new());
}

static NEXT_UI_CALLBACK: AtomicU64 = AtomicU64::new(1);
static NEXT_UI_TIMER: AtomicU64 = AtomicU64::new(1);
const COMPONENT_DRAIN_BUDGET: usize = 64;
const WINDOW_WORK_BUDGET: usize = 16;
const WINDOW_WORK_CAPACITY: usize = 4_096;

/// Dispatcher work registered on the UI thread and woken from any thread.
///
/// Clones refer to the same registration, which lasts until it is canceled or the app exits.
#[derive(Clone)]
pub(crate) struct UiCallback {
    dispatcher: CoreDispatcher,
    id: u64,
}

impl UiCallback {
    pub(crate) fn new(dispatcher: &CoreDispatcher, callback: impl Fn() + 'static) -> Self {
        let id = NEXT_UI_CALLBACK.fetch_add(1, Ordering::Relaxed);
        Self::register(dispatcher.clone(), id, callback)
    }

    /// Registers work that unregisters itself when it runs.
    pub(crate) fn once(callback: impl FnOnce() + 'static) -> windows_core::Result<Self> {
        let dispatcher = CoreDispatcher::current()?;
        let id = NEXT_UI_CALLBACK.fetch_add(1, Ordering::Relaxed);
        let callback = RefCell::new(Some(callback));
        Ok(Self::register(dispatcher, id, move || {
            UI_CALLBACKS.with(|callbacks| callbacks.borrow_mut().remove(&id));
            callback.borrow_mut().take().unwrap()();
        }))
    }

    fn register(dispatcher: CoreDispatcher, id: u64, callback: impl Fn() + 'static) -> Self {
        UI_CALLBACKS.with(|callbacks| {
            assert!(
                callbacks
                    .borrow_mut()
                    .insert(id, Rc::new(callback))
                    .is_none()
            );
        });
        Self { dispatcher, id }
    }

    /// Queues the callback. A dispatcher that is shutting down drops it.
    pub(crate) fn wake(&self) {
        self.try_wake().unwrap();
    }

    /// Queues the callback. Returns `false` when the dispatcher is shutting down and drops it.
    pub(crate) fn try_wake(&self) -> windows_core::Result<bool> {
        let id = self.id;
        let handler = DispatchedHandler::new(move || invoke_ui_callback(id));
        self.dispatcher
            .enqueue(CoreDispatcherPriority::Normal, &handler)
    }

    /// Runs the callback now. Only valid on the UI thread.
    pub(crate) fn invoke(&self) {
        invoke_ui_callback(self.id);
    }

    pub(crate) fn cancel(self) {
        remove_ui_callback(self.id);
    }
}

fn remove_ui_callback(id: u64) {
    let callback = UI_CALLBACKS.with(|callbacks| callbacks.borrow_mut().remove(&id));
    drop(callback);
}

fn invoke_ui_callback(id: u64) {
    let callback = UI_CALLBACKS.with(|callbacks| callbacks.borrow().get(&id).map(Rc::clone));
    if let Some(callback) = callback {
        callback();
    }
}

pub(crate) struct TimerRegistration {
    cancelled: AtomicBool,
    dispatcher: CoreDispatcher,
    id: u64,
    ui_thread: u32,
}

impl TimerRegistration {
    pub(crate) fn cancel(&self) {
        if self.cancelled.swap(true, Ordering::AcqRel) {
            return;
        }
        if windows_threading::thread_id() == self.ui_thread {
            cancel_timer(self.id);
            return;
        }
        let id = self.id;
        let handler = DispatchedHandler::new(move || cancel_timer(id));
        _ = self
            .dispatcher
            .enqueue(CoreDispatcherPriority::High, &handler);
    }
}

pub(crate) struct ComponentServices {
    dispatcher: CoreDispatcher,
}

struct DispatcherTimerState {
    callback: Option<Box<dyn FnOnce() + Send>>,
    tick: Option<windows_core::EventRevoker>,
    timer: DispatcherTimer,
}

impl ComponentServices {
    pub(crate) fn spawn_background(&self, work: Box<dyn FnOnce() + Send>) {
        windows_threading::submit(work);
    }

    pub(crate) fn set_timeout(
        &self,
        delay: Duration,
        callback: Box<dyn FnOnce() + Send>,
    ) -> Arc<TimerRegistration> {
        let id = NEXT_UI_TIMER.fetch_add(1, Ordering::Relaxed);
        let timer = DispatcherTimer::new().unwrap();
        timer
            .SetInterval(TimeSpan::try_from(delay).unwrap())
            .unwrap();

        let tick = timer.Tick(move |_, _| fire_timer(id)).unwrap();
        UI_TIMERS.with(|timers| {
            assert!(
                timers
                    .borrow_mut()
                    .insert(
                        id,
                        DispatcherTimerState {
                            callback: Some(callback),
                            tick: Some(tick),
                            timer: timer.clone(),
                        },
                    )
                    .is_none()
            );
        });
        timer.Start().unwrap();
        Arc::new(TimerRegistration {
            cancelled: AtomicBool::new(false),
            dispatcher: self.dispatcher.clone(),
            id,
            ui_thread: windows_threading::thread_id(),
        })
    }
}

fn cancel_timer(id: u64) {
    UI_TIMERS.with(|timers| {
        if let Some(mut state) = timers.borrow_mut().remove(&id) {
            state.callback.take();
            _ = state.timer.Stop();
            state.tick.take();
        }
    });
}

fn fire_timer(id: u64) {
    UI_TIMERS.with(|timers| {
        let Some(mut state) = timers.borrow_mut().remove(&id) else {
            return;
        };
        _ = state.timer.Stop();
        state.tick.take();
        if let Some(callback) = state.callback.take() {
            callback();
        }
    });
}

/// Queues application exit from Reactor's own drains. A dispatcher that rejects the work is
/// already shutting down.
fn queue_exit(dispatcher: &CoreDispatcher) {
    let handler = DispatchedHandler::new(exit_application);
    let _ = dispatcher.enqueue(CoreDispatcherPriority::Normal, &handler);
}

pub struct App;

/// Startup configuration shared by the application's independently dispatched views.
#[derive(Clone, Copy, Debug, Default)]
pub struct AppOptions {
    #[cfg(feature = "winui2")]
    resources: crate::muxc::ControlsResourcesVersion,
}

struct ComponentWindowState {
    host: ComponentHost,
    window: NativeWindow,
    lifecycle: Rc<Cell<ComponentWindowLifecycle>>,
    color_scheme_generation: Option<u64>,
    size_generation: Option<u64>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ComponentWindowLifecycle {
    Open,
    Closing,
    Closed,
}

impl ComponentWindowLifecycle {
    fn begin_close(&mut self) -> bool {
        if *self != Self::Open {
            return false;
        }
        *self = Self::Closing;
        true
    }

    fn mark_closed(&mut self) {
        *self = Self::Closed;
    }
}

struct ComponentWindow {
    drain: UiCallback,
    state: Rc<RefCell<Option<ComponentWindowState>>>,
}

impl ComponentWindow {
    fn dispose(self) {
        self.drain.cancel();
        drop(self.state);
    }
}

enum WindowWork {
    Activate(u64),
    Close(u64),
    Closed(u64),
    Input {
        root: ComponentNode,
        window: u64,
    },
    Publish {
        publication: WindowPublication,
        window: u64,
    },
    Size {
        generation: u64,
        size: WindowSize,
        window: u64,
    },
    ColorScheme {
        generation: u64,
        scheme: ColorScheme,
        window: u64,
    },
}

#[derive(Default)]
struct WindowDispatch {
    active: Cell<bool>,
    deferred: RefCell<Vec<UiCallback>>,
}

impl WindowDispatch {
    fn callback(
        self: &Rc<Self>,
        dispatcher: &CoreDispatcher,
        work: impl Fn() + 'static,
    ) -> UiCallback {
        let dispatch = Rc::clone(self);
        let registration = Rc::new(OnceCell::<UiCallback>::new());
        let wake = Rc::clone(&registration);
        let callback = UiCallback::new(dispatcher, move || {
            let wake = wake.get().unwrap();
            if dispatch.run(&work).is_none() {
                let mut deferred = dispatch.deferred.borrow_mut();
                if !deferred.iter().any(|callback| callback.id == wake.id) {
                    deferred.push(wake.clone());
                }
            }
        });
        assert!(registration.set(callback.clone()).is_ok());
        callback
    }

    /// Runs `work` unless an owner is already active, then wakes the callbacks deferred meanwhile.
    fn run<R>(&self, work: impl FnOnce() -> R) -> Option<R> {
        if self.active.replace(true) {
            return None;
        }
        // Native calls can pump a nested dispatcher loop. All window and application drivers
        // share this boundary so a nested wake cannot reenter an active owner.
        let result = work();
        self.active.set(false);
        let deferred = std::mem::take(&mut *self.deferred.borrow_mut());
        for callback in deferred {
            callback.wake();
        }
        Some(result)
    }
}

#[derive(Default)]
struct LiveWindowServices {
    active: Cell<bool>,
    pending: RefCell<VecDeque<WindowWork>>,
    wake: RefCell<Option<UiCallback>>,
    wake_pending: Cell<bool>,
    dispatch: Rc<WindowDispatch>,
}

impl LiveWindowServices {
    fn activate(&self, wake: UiCallback) {
        self.active.set(true);
        *self.wake.borrow_mut() = Some(wake);
        if !self.pending.borrow().is_empty() {
            self.rearm();
        }
    }

    fn deactivate(&self) {
        self.active.set(false);
        self.pending.borrow_mut().clear();
        self.wake.borrow_mut().take();
        self.wake_pending.set(false);
    }

    fn has_pending(&self) -> bool {
        !self.pending.borrow().is_empty()
    }

    fn push(&self, work: WindowWork) -> bool {
        if !self.active.get() {
            return false;
        }
        {
            let mut pending = self.pending.borrow_mut();
            if pending.len() >= WINDOW_WORK_CAPACITY {
                return false;
            }
            pending.push_back(work);
        }
        self.rearm();
        true
    }

    fn push_durable(&self, work: WindowWork, matches: impl Fn(&WindowWork) -> bool) -> bool {
        if !self.active.get() {
            return false;
        }
        // Committed state cannot be rejected. Each caller matches one semantic owner so repeated
        // updates replace one bounded queue entry instead of growing with event volume.
        let retired = {
            let mut pending = self.pending.borrow_mut();
            let retired = pending
                .iter()
                .rposition(matches)
                .and_then(|index| pending.remove(index));
            pending.push_back(work);
            retired
        };
        drop(retired);
        self.rearm();
        true
    }

    fn publish(&self, publication: WindowPublication, window: u64) -> bool {
        self.push_durable(
            WindowWork::Publish {
                publication,
                window,
            },
            |work| matches!(work, WindowWork::Publish { window: current, .. } if *current == window),
        )
    }

    fn update_input(&self, root: ComponentNode, window: u64) -> bool {
        self.push_durable(
            WindowWork::Input { root, window },
            |work| matches!(work, WindowWork::Input { window: current, .. } if *current == window),
        )
    }

    fn take_publication(&self, window: u64) -> Option<WindowPublication> {
        let mut pending = self.pending.borrow_mut();
        let index = pending.iter().position(
            |work| matches!(work, WindowWork::Publish { window: current, .. } if *current == window),
        )?;
        let WindowWork::Publish { publication, .. } = pending.remove(index).unwrap() else {
            unreachable!()
        };
        Some(publication)
    }

    fn size(&self, generation: u64, size: WindowSize, window: u64) -> bool {
        self.push_durable(
            WindowWork::Size {
                generation,
                size,
                window,
            },
            |work| {
                matches!(
                    work,
                    WindowWork::Size {
                        generation: current_generation,
                        window: current_window,
                        ..
                    } if *current_generation == generation && *current_window == window
                )
            },
        )
    }

    fn color_scheme(&self, generation: u64, scheme: ColorScheme, window: u64) -> bool {
        self.push_durable(
            WindowWork::ColorScheme {
                generation,
                scheme,
                window,
            },
            |work| {
                matches!(
                    work,
                    WindowWork::ColorScheme {
                        generation: current_generation,
                        window: current_window,
                        ..
                    } if *current_generation == generation && *current_window == window
                )
            },
        )
    }

    fn push_critical(&self, work: WindowWork) -> bool {
        if !self.active.get() {
            return false;
        }
        self.pending.borrow_mut().push_back(work);
        self.rearm();
        true
    }

    fn pop(&self) -> Option<WindowWork> {
        self.pending.borrow_mut().pop_front()
    }

    fn rearm(&self) {
        if self.wake_pending.replace(true) {
            return;
        }
        if let Some(wake) = self.wake.borrow().as_ref() {
            wake.wake();
        }
    }

    fn begin_drain(&self) {
        self.wake_pending.set(false);
    }
}

pub(crate) struct WindowServices {
    application: Rc<LiveWindowServices>,
    window: u64,
}

impl WindowServices {
    pub(crate) fn open_window<W: Component>(&self, input: W::Input, policy: WindowPolicy) -> bool
    where
        W::Input: Send,
    {
        if !self.application.active.get() {
            return false;
        }
        open_secondary_view::<W>(input, policy).unwrap_or(false)
    }

    pub(crate) fn publish_window(&self, publication: WindowPublication) {
        _ = self.application.publish(publication, self.window);
    }

    pub(crate) fn activate_window(&self) -> bool {
        self.application.push(WindowWork::Activate(self.window))
    }

    pub(crate) fn close_window(&self) -> bool {
        self.application.push(WindowWork::Close(self.window))
    }
}

// UWP owns the UI thread for every view. Pass only the initial input across
// apartments and build the entire component graph on the destination thread.
fn open_secondary_view<W: Component>(
    input: W::Input,
    policy: WindowPolicy,
) -> windows_core::Result<bool>
where
    W::Input: Send,
{
    let view = CoreApplication::CreateNewViewFromMainView()?;
    let dispatcher = view.cast::<ICoreApplicationView2>()?.Dispatcher()?;
    #[cfg(feature = "winui2")]
    let resources = muxc::current_resources();
    let startup = Mutex::new(Some((input, policy)));
    dispatcher.enqueue(
        CoreDispatcherPriority::Normal,
        &DispatchedHandler::new(move || {
            let Some((input, policy)) = startup.lock().unwrap().take() else {
                return;
            };
            SECONDARY_VIEW.set(true);
            #[cfg(feature = "winui2")]
            if muxc::initialize_view(resources).is_err() {
                exit_ui_thread();
                return;
            }
            if show_secondary_view(component::<W>("root", input), policy).is_err() {
                exit_ui_thread();
            }
        }),
    )
}

fn show_secondary_view(root: ComponentNode, policy: WindowPolicy) -> windows_core::Result<()> {
    let dispatcher = CoreDispatcher::current()?;
    let view = bindings::ApplicationView::GetForCurrentView()?;
    let application = LiveApplication::new(&dispatcher, true);
    application.open(root, policy)?;
    let closing = dispatcher.clone();
    let consolidated = view.Consolidated(move |_, _| queue_exit(&closing))?;
    HOST.with(|host| *host.borrow_mut() = Some(Box::new((application, consolidated))));
    ApplicationViewSwitcher::TryShowAsStandaloneAsync(view.Id()?)?.when(move |shown| {
        if !matches!(shown, Ok(true)) {
            queue_exit(&dispatcher);
        }
    })
}

struct LiveApplicationState {
    dispatcher: CoreDispatcher,
    services: Arc<ComponentServices>,
    exit_when_empty: bool,
    next_window: u64,
    windows: HashMap<u64, ComponentWindow>,
    changed: Option<UiCallback>,
}

struct LiveApplication {
    drain_requests: UiCallback,
    services: Rc<LiveWindowServices>,
    state: Rc<RefCell<LiveApplicationState>>,
}

impl LiveApplication {
    fn new(dispatcher: &CoreDispatcher, exit_when_empty: bool) -> Self {
        let services = Rc::new(LiveWindowServices::default());
        let state = Rc::new(RefCell::new(LiveApplicationState {
            dispatcher: dispatcher.clone(),
            services: Arc::new(ComponentServices {
                dispatcher: dispatcher.clone(),
            }),
            exit_when_empty,
            next_window: 1,
            windows: HashMap::new(),
            changed: None,
        }));
        let drain_state = Rc::clone(&state);
        let drain_services = Rc::clone(&services);
        let drain_requests = services.dispatch.callback(dispatcher, move || {
            drain_window_requests(&drain_state, &drain_services);
        });
        services.activate(drain_requests.clone());
        Self {
            drain_requests,
            services,
            state,
        }
    }

    fn open(&self, root: ComponentNode, policy: WindowPolicy) -> windows_core::Result<()> {
        open_component_window(&self.state, &self.services, root, policy).map(|_| ())
    }
}

impl Drop for LiveApplication {
    fn drop(&mut self) {
        self.services.deactivate();
        self.drain_requests.clone().cancel();
        let windows = std::mem::take(&mut self.state.borrow_mut().windows);
        for (_, window) in windows {
            window.dispose();
        }
    }
}

impl App {
    /// Select the global XAML control resources before starting the application.
    /// The default keeps the system dictionaries and control styles.
    #[cfg(feature = "winui2")]
    pub fn with_resources(resources: crate::muxc::ControlsResourcesVersion) -> AppOptions {
        AppOptions { resources }
    }

    /// Runs a component in one window. The application exits when its last window closes.
    pub fn run_component<C: Component>(input: C::Input) -> windows_core::Result<()>
    where
        C::Input: Send,
    {
        Self::run_component_with_policy::<C>(input, WindowPolicy::new())
    }

    pub fn run_component_with_policy<C: Component>(
        input: C::Input,
        policy: WindowPolicy,
    ) -> windows_core::Result<()>
    where
        C::Input: Send,
    {
        AppOptions::default().run_component_with_policy::<C>(input, policy)
    }
}

impl AppOptions {
    #[cfg(feature = "winui2")]
    pub fn run_component<C: Component>(self, input: C::Input) -> windows_core::Result<()>
    where
        C::Input: Send,
    {
        self.run_component_with_policy::<C>(input, WindowPolicy::new())
    }

    pub fn run_component_with_policy<C: Component>(
        self,
        input: C::Input,
        policy: WindowPolicy,
    ) -> windows_core::Result<()>
    where
        C::Input: Send,
    {
        run(self, move |dispatcher| {
            let application = LiveApplication::new(dispatcher, true);
            application.open(component::<C>("root", input), policy)?;
            Ok(application)
        })
    }
}

/// Starts UWP on the current thread and runs until the application exits.
///
/// `startup` creates the host that owns the application's windows. The host is dropped before
/// the remaining dispatcher registrations and the UWP application object.
fn run<T: 'static>(
    _options: AppOptions,
    startup: impl FnOnce(&CoreDispatcher) -> windows_core::Result<T> + Send + 'static,
) -> windows_core::Result<()> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() };
        }
    }
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
    }
    let _apartment = Apartment;

    // UWP invokes initialization on a separate UI thread. Only transfer the
    // startup factory across apartments, never the host or its XAML objects.
    let startup = Mutex::new(Some(startup));
    let result = Arc::new(Mutex::new(Ok(())));
    let init_result = Arc::clone(&result);
    let start = Application::Start(&ApplicationInitializationCallback::new(move |_| {
        let Some(startup) = startup.lock().unwrap().take() else {
            return;
        };
        let launch_result = Arc::clone(&init_result);
        let on_launched = Box::new(move || {
            match CoreDispatcher::current().and_then(|queue| {
                #[cfg(feature = "winui2")]
                muxc::initialize_view(_options.resources)?;
                startup(&queue)
            }) {
                Ok(host) => HOST.with(|slot| *slot.borrow_mut() = Some(Box::new(host))),
                Err(error) => {
                    *launch_result.lock().unwrap() = Err(error);
                    exit_ui_thread();
                }
            }
            Ok(())
        });
        if let Err(error) = create_application(on_launched) {
            *init_result.lock().unwrap() = Err(error);
            exit_ui_thread();
        }
    }));
    let callback_result = std::mem::replace(&mut *result.lock().unwrap(), Ok(()));
    start.and(callback_result)
}

fn window_host(state: &mut Option<ComponentWindowState>) -> Option<&mut ComponentHost> {
    state.as_mut().map(|state| &mut state.host)
}

fn open_component_window(
    application: &Rc<RefCell<LiveApplicationState>>,
    services: &Rc<LiveWindowServices>,
    root: ComponentNode,
    policy: WindowPolicy,
) -> windows_core::Result<u64> {
    let id = {
        let mut application = application.borrow_mut();
        let id = application.next_window;
        application.next_window += 1;
        id
    };
    let (dispatcher, component_services) = {
        let application = application.borrow();
        (application.dispatcher.clone(), application.services.clone())
    };
    let state = Rc::new(RefCell::new(None::<ComponentWindowState>));
    let ui_services = Rc::new(WindowServices {
        application: Rc::clone(services),
        window: id,
    });
    let mut host = ComponentHost::mount_with_all_services(
        SharedWinUiAdapter::default(),
        component_services,
        ui_services,
        [root],
    );
    let drain_state = Rc::clone(&state);
    let changed_application = Rc::downgrade(application);
    let drain = services.dispatch.callback(&dispatcher, move || {
        let mut drain = drain_state
            .borrow_mut()
            .as_mut()
            .unwrap()
            .host
            .begin_drain(COMPONENT_DRAIN_BUDGET);
        drive_host(&drain_state, window_host, |host| {
            host.drain_step(&mut drain)
        });
        if let Some(state) = drain_state.borrow_mut().as_mut() {
            state.host.end_drain(drain);
        }
        if let Some(application) = changed_application.upgrade()
            && let Some(changed) = &application.borrow().changed
        {
            changed.wake();
        }
    });
    host.set_drain(&drain);
    let realize_state = Rc::downgrade(&state);
    let realize_dispatch = Rc::clone(&services.dispatch);
    host.set_realizer(move || {
        let Some(state) = realize_state.upgrade() else {
            return;
        };
        // Layout forced while this window applies a batch realizes rows within that batch. Layout
        // forced while the host or adapter is borrowed, or while another driver is active, keeps
        // the queued realization for the next drain.
        let Ok(applying) = state.try_borrow().map(|state| {
            state.as_ref().map(|state| {
                (
                    state.host.in_flight(),
                    state.host.runtime().adapter().is_available(),
                )
            })
        }) else {
            return;
        };
        let realize = || {
            drive_host(&state, window_host, ComponentHost::next_realization_batch);
            if let Some(state) = state.borrow().as_ref() {
                state.host.rearm_wake();
            }
        };
        match applying {
            Some((true, true)) => realize(),
            Some((false, true)) => _ = realize_dispatch.run(realize),
            _ => {}
        }
    });
    let root = host.runtime().graph().root().unwrap();
    let mut window = match host
        .runtime()
        .adapter()
        .create_window_with_policy(root, &policy)
    {
        Ok(window) => window,
        Err(error) => {
            drain.cancel();
            return Err(error.into());
        }
    };
    let close_services = Rc::clone(services);
    let lifecycle = Rc::new(Cell::new(ComponentWindowLifecycle::Open));
    let closed_lifecycle = Rc::clone(&lifecycle);
    if let Err(error) = window.set_closed(move || {
        let mut lifecycle = closed_lifecycle.get();
        lifecycle.mark_closed();
        closed_lifecycle.set(lifecycle);
        close_services.push_critical(WindowWork::Closed(id));
    }) {
        drain.cancel();
        return Err(error.into());
    }
    let native = window.clone();
    *state.borrow_mut() = Some(ComponentWindowState {
        host,
        window,
        lifecycle,
        color_scheme_generation: None,
        size_generation: None,
    });
    let publication = services.take_publication(id).unwrap();
    let initialized = apply_component_window_publication(
        state.borrow_mut().as_mut().unwrap(),
        services,
        id,
        publication,
        true,
    );
    if let Err(error) = initialized {
        drain.cancel();
        return Err(error);
    }
    assert!(
        application
            .borrow_mut()
            .windows
            .insert(id, ComponentWindow { drain, state },)
            .is_none()
    );
    if let Err(error) = native.activate() {
        if let Some(window) = application.borrow_mut().windows.remove(&id) {
            window.dispose();
        }
        return Err(error.into());
    }
    Ok(id)
}

fn apply_component_window_publication(
    state: &mut ComponentWindowState,
    services: &Rc<LiveWindowServices>,
    window: u64,
    publication: WindowPublication,
    initial: bool,
) -> windows_core::Result<()> {
    let size_generation = publication.on_size.map(|observer| observer.generation);
    let color_scheme_generation = publication
        .on_color_scheme
        .map(|observer| observer.generation);
    if state.size_generation != size_generation {
        state.size_generation = size_generation;
        let observer = size_generation.map(|generation| {
            let services = Rc::clone(services);
            Rc::new(move |size| {
                _ = services.size(generation, size, window);
            }) as Rc<dyn Fn(WindowSize)>
        });
        state.window.set_size_observer(observer)?;
    }
    state.window.apply_publication(
        publication.title.as_deref(),
        publication.visuals.as_ref(),
        initial,
    )?;
    if state.color_scheme_generation != color_scheme_generation {
        state.color_scheme_generation = color_scheme_generation;
        let observer = color_scheme_generation.map(|generation| {
            let services = Rc::clone(services);
            Rc::new(move |scheme| {
                _ = services.color_scheme(generation, scheme, window);
            }) as Rc<dyn Fn(ColorScheme)>
        });
        state.window.set_color_scheme_observer(observer)?;
    }
    Ok(())
}

fn drain_window_requests(
    application: &Rc<RefCell<LiveApplicationState>>,
    services: &Rc<LiveWindowServices>,
) {
    services.begin_drain();
    for _ in 0..WINDOW_WORK_BUDGET {
        let Some(work) = services.pop() else {
            break;
        };
        match work {
            WindowWork::Activate(id) => {
                let window = {
                    let application = application.borrow();
                    application.windows.get(&id).and_then(|window| {
                        let state = window.state.borrow();
                        let state = state.as_ref()?;
                        (state.lifecycle.get() == ComponentWindowLifecycle::Open)
                            .then(|| state.window.clone())
                    })
                };
                if let Some(window) = window {
                    window.activate().unwrap();
                }
            }
            WindowWork::Close(id) => {
                let window = {
                    let application = application.borrow();
                    application.windows.get(&id).and_then(|window| {
                        let mut state = window.state.borrow_mut();
                        let state = state.as_mut()?;
                        let mut lifecycle = state.lifecycle.get();
                        let closing = lifecycle.begin_close();
                        state.lifecycle.set(lifecycle);
                        closing.then(|| state.window.clone())
                    })
                };
                if window.is_some() {
                    // Closing the main UWP view with Window.Close is forbidden.
                    queue_exit(&application.borrow().dispatcher);
                }
            }
            WindowWork::Closed(id) => {
                close_component_window(application, services, id);
            }
            WindowWork::Input { root, window } => {
                let application = application.borrow();
                if let Some(window) = application.windows.get(&window) {
                    let mut state = window.state.borrow_mut();
                    if let Some(state) = state.as_mut()
                        && state.lifecycle.get() == ComponentWindowLifecycle::Open
                    {
                        state.host.update_root(root);
                    }
                }
            }
            WindowWork::Publish {
                publication,
                window,
            } => {
                let application = application.borrow();
                let Some(window_state) = application.windows.get(&window) else {
                    continue;
                };
                let mut state = window_state.state.borrow_mut();
                let Some(state) = state.as_mut() else {
                    continue;
                };
                if state.lifecycle.get() != ComponentWindowLifecycle::Open {
                    continue;
                }
                apply_component_window_publication(state, services, window, publication, false)
                    .unwrap();
            }
            WindowWork::ColorScheme {
                generation,
                scheme,
                window,
            } => {
                let callback = {
                    let application = application.borrow();
                    application.windows.get(&window).and_then(|window| {
                        let state = window.state.borrow();
                        let state = state.as_ref()?;
                        (state.lifecycle.get() == ComponentWindowLifecycle::Open)
                            .then(|| state.host.window_color_scheme_callback(generation))
                            .flatten()
                    })
                };
                if let Some(callback) = callback {
                    callback.call(scheme);
                }
            }
            WindowWork::Size {
                generation,
                size,
                window,
            } => {
                let callback = {
                    let application = application.borrow();
                    application.windows.get(&window).and_then(|window| {
                        let state = window.state.borrow();
                        let state = state.as_ref()?;
                        (state.lifecycle.get() == ComponentWindowLifecycle::Open)
                            .then(|| state.host.window_size_callback(generation))
                            .flatten()
                    })
                };
                if let Some(callback) = callback {
                    callback.call(size);
                }
            }
        }
    }
    if services.has_pending() {
        services.rearm();
    } else {
        exit_if_no_windows(application);
    }
    if let Some(changed) = &application.borrow().changed {
        changed.wake();
    }
}

fn close_component_window(
    application: &Rc<RefCell<LiveApplicationState>>,
    services: &Rc<LiveWindowServices>,
    id: u64,
) {
    let (window, exit, dispatcher) = {
        let mut application = application.borrow_mut();
        let window = application.windows.remove(&id);
        let exit = application.exit_when_empty
            && application.windows.is_empty()
            && !services.has_pending();
        (window, exit, application.dispatcher.clone())
    };
    if let Some(window) = window {
        window.dispose();
    }
    if exit {
        queue_exit(&dispatcher);
    }
}

fn exit_if_no_windows(application: &Rc<RefCell<LiveApplicationState>>) {
    let application = application.borrow();
    if application.exit_when_empty && application.windows.is_empty() {
        queue_exit(&application.dispatcher);
    }
}

fn exit_application() {
    // Drop on the UI thread, outside all dispatcher and timer borrows.
    let host = HOST.with(|slot| slot.borrow_mut().take());
    drop(host);
    let timers = UI_TIMERS.with(|slot| std::mem::take(&mut *slot.borrow_mut()));
    drop(timers);
    let callbacks = UI_CALLBACKS.with(|slot| std::mem::take(&mut *slot.borrow_mut()));
    drop(callbacks);
    local::clear();
    if SECONDARY_VIEW.get() {
        // Window.Close is valid only on a secondary UWP view.
        let _ = Window::Current().and_then(|window| window.Close());
    } else {
        let _ = Application::Current().and_then(|app| app.Exit());
    }
}

fn exit_ui_thread() {
    if !matches!(
        CoreDispatcher::current().and_then(|queue| queue.enqueue(
            CoreDispatcherPriority::High,
            &DispatchedHandler::new(exit_application)
        )),
        Ok(true)
    ) {
        exit_application();
    }
}

#[cfg(test)]
#[path = "../../tests/native/app.rs"]
mod tests;
