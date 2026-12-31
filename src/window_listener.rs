use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// A listener on the window, removed when dropped. Not passive, so it can
/// cancel an event's default.
pub(crate) struct WindowListener {
    kind: &'static str,
    closure: Closure<dyn Fn(web_sys::Event)>,
}

impl WindowListener {
    pub(crate) fn new(kind: &'static str, f: impl Fn(web_sys::Event) + 'static) -> Option<Self> {
        let closure = Closure::<dyn Fn(web_sys::Event)>::new(f);
        web_sys::window()?
            .add_event_listener_with_callback(kind, closure.as_ref().unchecked_ref())
            .ok()?;
        Some(Self { kind, closure })
    }
}

impl Drop for WindowListener {
    fn drop(&mut self) {
        if let Some(window) = web_sys::window() {
            _ = window.remove_event_listener_with_callback(
                self.kind,
                self.closure.as_ref().unchecked_ref(),
            );
        }
    }
}
