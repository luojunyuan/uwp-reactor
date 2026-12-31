use super::*;
use crate::Application;

struct ApplicationHost<A: Application> {
    state: Rc<RefCell<Option<ApplicationState<A>>>>,
    drain: UiCallback,
}

struct ApplicationState<A: Application> {
    model: A,
    input: A::Input,
    context: ApplicationContext<A>,
    messages: ApplicationMessages<A::Message>,
    application: LiveApplication,
    windows: HashMap<Key, WindowSlot>,
    pending_show: Vec<Key>,
    exiting: bool,
}

struct WindowSlot {
    root: ComponentNode,
    instance: Option<u64>,
}

impl App {
    /// Runs an application with one visible UWP window.
    pub fn run_application<A: Application>(input: A::Input) -> windows_core::Result<()>
    where
        A::Input: Send,
    {
        AppOptions::default().run_application::<A>(input)
    }
}

impl AppOptions {
    pub fn run_application<A: Application>(self, input: A::Input) -> windows_core::Result<()>
    where
        A::Input: Send,
    {
        run(self, move |dispatcher| {
            Ok(ApplicationHost::<A>::new(dispatcher, input))
        })
    }
}

impl<A: Application> ApplicationHost<A> {
    fn new(dispatcher: &CoreDispatcher, input: A::Input) -> Self {
        let state: Rc<RefCell<Option<ApplicationState<A>>>> = Rc::new(RefCell::new(None));
        let weak = Rc::downgrade(&state);
        let application = LiveApplication::new(dispatcher, false);
        let drain = application.services.dispatch.callback(dispatcher, move || {
            if let Some(state) = weak.upgrade()
                && let Some(state) = state.borrow_mut().as_mut()
            {
                state.drain();
            }
        });
        let host = Self { state, drain };
        let wake = host.drain.clone();
        let messages = ApplicationMessages::new(move || wake.wake());
        let context = ApplicationContext {
            sender: messages.sender(),
            commands: RefCell::new(Vec::new()),
        };
        application.state.borrow_mut().changed = Some(host.drain.clone());
        let model = A::create(&input, &context);
        let mut state = ApplicationState {
            model,
            input,
            context,
            messages,
            application,
            windows: HashMap::new(),
            pending_show: Vec::new(),
            exiting: false,
        };
        state.render();
        *host.state.borrow_mut() = Some(state);
        host.drain.wake();
        host
    }
}

impl<A: Application> Drop for ApplicationHost<A> {
    fn drop(&mut self) {
        self.drain.clone().cancel();
        self.state.borrow_mut().take();
    }
}

impl<A: Application> Drop for ApplicationState<A> {
    fn drop(&mut self) {
        self.application.state.borrow_mut().changed = None;
    }
}

impl<A: Application> ApplicationState<A> {
    fn render(&mut self) {
        if self
            .context
            .commands
            .borrow()
            .iter()
            .any(|command| matches!(command, ApplicationCommand::Exit))
        {
            return;
        }
        let view = self.model.view(
            &self.input,
            &ApplicationViewContext {
                sender: self.messages.sender(),
            },
        );
        view.validate();

        let window_keys: HashSet<_> = view.windows.iter().map(|(key, _)| key.clone()).collect();
        let removed: Vec<_> = self
            .windows
            .keys()
            .filter(|key| !window_keys.contains(*key))
            .cloned()
            .collect();
        for key in removed {
            let slot = self.windows.remove(&key).unwrap();
            self.pending_show.retain(|pending| pending != &key);
            if let Some(id) = slot.instance {
                self.application
                    .services
                    .push_critical(WindowWork::Close(id));
            }
        }
        for (key, root) in view.windows {
            if let Some(slot) = self.windows.get_mut(&key) {
                slot.root = root.clone();
                if let Some(id) = slot.instance {
                    self.application.services.update_input(root, id);
                }
            } else {
                self.windows.insert(
                    key,
                    WindowSlot {
                        root,
                        instance: None,
                    },
                );
            }
        }
    }

    fn drain(&mut self) {
        if self.exiting {
            return;
        }
        let mut changed = false;
        for _ in 0..COMPONENT_DRAIN_BUDGET {
            let Some(message) = self.messages.pop() else {
                break;
            };
            self.model.update(message, &self.context);
            changed = true;
            if self
                .context
                .commands
                .borrow()
                .iter()
                .any(|command| matches!(command, ApplicationCommand::Exit))
            {
                break;
            }
        }
        if changed {
            self.render();
        }
        let commands = std::mem::take(&mut *self.context.commands.borrow_mut());
        if commands
            .iter()
            .any(|command| matches!(command, ApplicationCommand::Exit))
        {
            self.exiting = true;
            queue_exit(&self.application.state.borrow().dispatcher);
            return;
        }
        for command in commands {
            if let ApplicationCommand::Show(key) = command {
                assert!(
                    self.windows.contains_key(&key),
                    "application window key {key:?} is not declared"
                );
                if !self.pending_show.contains(&key) {
                    self.pending_show.push(key);
                }
            }
        }
        // A UWP view owns one Window. Keep additional requests pending until it closes.
        let pending = self.pending_show.clone();
        for key in pending {
            let slot = self.windows.get_mut(&key).unwrap();
            if slot.instance.is_some_and(|id| {
                self.application
                    .services
                    .pending
                    .borrow()
                    .iter()
                    .any(|work| {
                        matches!(work, WindowWork::Close(current) | WindowWork::Closed(current)
                        | WindowWork::Input { window: current, .. }
                        | WindowWork::Publish { window: current, .. } if *current == id)
                    })
            }) {
                continue;
            }
            let instance = slot.instance.and_then(|id| {
                self.application
                    .state
                    .borrow()
                    .windows
                    .get(&id)
                    .map(|window| {
                        let state = window.state.borrow();
                        let state = state.as_ref().unwrap();
                        (
                            state.lifecycle.get(),
                            state.window.clone(),
                            state.host.has_pending_input(),
                        )
                    })
            });
            match instance {
                Some((ComponentWindowLifecycle::Open, window, false)) => {
                    window.restore_and_activate().unwrap();
                    self.pending_show.retain(|pending| pending != &key);
                }
                Some(_) => {}
                None => {
                    if !self.application.state.borrow().windows.is_empty() {
                        continue;
                    }
                    slot.instance = Some(
                        open_component_window(
                            &self.application.state,
                            &self.application.services,
                            slot.root.clone(),
                            WindowPolicy::new(),
                        )
                        .unwrap(),
                    );
                    self.pending_show.retain(|pending| pending != &key);
                }
            }
        }
        let pending_messages = !self.messages.is_empty();
        if pending_messages {
            self.application
                .state
                .borrow()
                .changed
                .as_ref()
                .unwrap()
                .wake();
        } else if self.pending_show.is_empty()
            && !self.application.services.has_pending()
            && self.application.state.borrow().windows.is_empty()
        {
            self.exiting = true;
            queue_exit(&self.application.state.borrow().dispatcher);
        }
    }
}
