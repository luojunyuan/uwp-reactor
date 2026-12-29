use std::sync::{Arc, Mutex};

use crate::Result;
use crate::component::Component;
use crate::native::{Runtime, drain_messages, message_dispatcher};

use super::reconcile_node;

pub(crate) fn render<C: Component>(runtime: &Arc<Mutex<Runtime<C>>>) -> Result<()> {
    let weak = Arc::downgrade(runtime);
    let dispatcher = message_dispatcher(runtime);
    let (view, old_root, window) = {
        let mut runtime = runtime.lock().expect("runtime mutex poisoned");
        let view = runtime.view(dispatcher);
        (view, runtime.root.take(), runtime.window.clone())
    };

    let mounted = reconcile_node(view, old_root, &weak)?;
    window.set_content(&mounted.element)?;
    let queue = {
        let mut runtime = runtime.lock().expect("runtime mutex poisoned");
        runtime.root = Some(mounted);
        runtime.message_queue.clone()
    };
    drain_messages(&weak, &queue);
    Ok(())
}
