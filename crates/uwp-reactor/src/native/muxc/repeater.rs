use super::*;
use native::Microsoft::UI::Xaml::Controls as mux;

impl NativeVirtualItems {
    pub(in crate::native::xaml) fn new_repeater(
        element: &native::UIElement,
        collection: ObjectId,
        keys: &Arc<Vec<u64>>,
        revision: u64,
        queue: Rc<NativeEventQueue>,
    ) -> windows_core::Result<Self> {
        let repeater = element.cast::<mux::IItemsRepeater>()?;
        // The default layout can realize every row under Version1. Keep an
        // independent virtualizing layout for each repeater in every theme.
        let layout = mux::StackLayout::new()?;
        repeater.SetLayout(&layout.cast::<mux::Layout>()?)?;
        let source = ComObject::new(NativeVirtualSource::new(Arc::clone(keys))?);
        let source_revision = Rc::new(Cell::new(revision));
        let shells = Rc::new(RealizedShells::default());

        // WinUI recycles this template's root. Reactor independently recycles
        // its inner shell so a late Recycle never clears a newly bound row.
        let template = native::XamlReader::Load(
            "<DataTemplate xmlns='http://schemas.microsoft.com/winfx/2006/xaml/presentation'>\
             <ContentControl IsTabStop='False' HorizontalContentAlignment='Stretch'/>\
             </DataTemplate>",
        )?;
        repeater.SetItemTemplate(&template)?;
        let prepared = repeater.ElementPrepared(local::handler::<
            _,
            mux::ItemsRepeaterElementPreparedEventArgs,
            _,
        >({
            let queue = Rc::clone(&queue);
            let shells = Rc::clone(&shells);
            let source = source.clone();
            move |_, args| {
                let Some(args) = args.as_ref() else { return };
                let Ok(index) = usize::try_from(args.Index().unwrap()) else {
                    return;
                };
                let Some(token) = source.keys.lock().unwrap().get(index) else {
                    return;
                };
                let element = args.Element().unwrap();
                let id = com_identity(&element).unwrap();
                let content = element.cast::<native::IContentControl>().unwrap();
                let container = shells.attach(id, &content).unwrap();
                queue.queue_realization(RealizationRequest::RealizeKey {
                    collection,
                    container,
                    index,
                    token,
                });
                queue.realize_now();
            }
        }))?;
        let clearing = repeater.ElementClearing(local::handler::<
            _,
            mux::ItemsRepeaterElementClearingEventArgs,
            _,
        >({
            let revision = Rc::clone(&source_revision);
            let shells = Rc::clone(&shells);
            move |_, args| {
                let Some(args) = args.as_ref() else { return };
                let element = args.Element().unwrap();
                let id = com_identity(&element).unwrap();
                shells
                    .detach(id, &queue, collection, revision.get())
                    .unwrap();
                element
                    .cast::<native::IContentControl>()
                    .unwrap()
                    .SetContent(None::<&IInspectable>)
                    .unwrap();
            }
        }))?;
        let items: IObservableVector<IInspectable> = source.to_interface();
        repeater.SetItemsSource(&items)?;
        Ok(Self {
            _changed: prepared,
            _clearing: Some(clearing),
            source,
            source_revision,
            shells,
        })
    }
}
