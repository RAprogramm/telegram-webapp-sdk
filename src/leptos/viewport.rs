// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use leptos::prelude::*;
use send_wrapper::SendWrapper;

use crate::webapp::TelegramWebApp;

/// Snapshot of `Telegram.WebApp`'s viewport-related properties.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ViewportState {
    /// Current visible viewport height in CSS pixels.
    pub height:        f64,
    /// Stable viewport height (does not change while the user pulls the chat).
    pub stable_height: f64,
    /// Whether the mini app is currently expanded.
    pub is_expanded:   bool
}

impl ViewportState {
    fn snapshot(app: Option<&TelegramWebApp>) -> Self {
        app.map_or_else(Self::default, |app| Self {
            height:        app.viewport_height().unwrap_or(0.0),
            stable_height: app.viewport_stable_height().unwrap_or(0.0),
            is_expanded:   app.is_expanded()
        })
    }
}

/// Leptos reactive hook over `Telegram.WebApp` viewport state.
///
/// The returned [`ReadSignal`] starts with a snapshot taken at mount time and
/// updates whenever Telegram fires `viewportChanged`. The underlying event
/// subscription is automatically removed when the owning Leptos scope is
/// disposed.
///
/// # Examples
/// ```no_run
/// use leptos::prelude::*;
/// use telegram_webapp_sdk::leptos::use_viewport;
///
/// #[component]
/// fn ViewportBadge() -> impl IntoView {
///     let viewport = use_viewport();
///     view! { <span>{ move || viewport.get().height }</span> }
/// }
/// ```
#[must_use]
pub fn use_viewport() -> ReadSignal<ViewportState> {
    let app = TelegramWebApp::instance();
    let signal = RwSignal::new(ViewportState::snapshot(app.as_ref()));

    if let Some(app) = app {
        let app_for_handler = app.clone();
        let writer = signal;
        if let Ok(handle) = app.on_viewport_changed(move || {
            writer.set(ViewportState::snapshot(Some(&app_for_handler)));
        }) {
            let wrapped = SendWrapper::new(handle);
            on_cleanup(move || {
                drop(wrapped);
            });
        }
    }

    signal.read_only()
}

#[cfg(all(test, feature = "leptos"))]
mod tests {
    use js_sys::{Function, Object, Reflect};
    use leptos::prelude::*;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use super::{ViewportState, use_viewport};

    wasm_bindgen_test_configure!(run_in_browser);

    fn install_webapp() -> Object {
        let win = window().expect("window");
        let telegram = Object::new();
        let webapp = Object::new();
        let handlers = Object::new();
        let on_event = Function::new_with_args("name", "this.handlers[name] = arguments[1];");
        let off_event = Function::new_with_args("name", "this.handlers[name] = undefined;");
        let _ = Reflect::set(&webapp, &"handlers".into(), &handlers);
        let _ = Reflect::set(&webapp, &"onEvent".into(), &on_event);
        let _ = Reflect::set(&webapp, &"offEvent".into(), &off_event);
        let _ = Reflect::set(&webapp, &"viewportHeight".into(), &JsValue::from_f64(600.0));
        let _ = Reflect::set(
            &webapp,
            &"viewportStableHeight".into(),
            &JsValue::from_f64(640.0)
        );
        let _ = Reflect::set(&webapp, &"isExpanded".into(), &JsValue::from(true));
        let _ = Reflect::set(&telegram, &"WebApp".into(), &webapp);
        let _ = Reflect::set(&win, &"Telegram".into(), &telegram);
        webapp
    }

    fn fire(webapp: &Object, name: &str) {
        let handlers = Reflect::get(webapp, &"handlers".into()).expect("handlers");
        let handlers: Object = handlers.dyn_into().expect("handlers object");
        let handler = Reflect::get(&handlers, &name.into()).expect("handler slot");
        let handler = handler.dyn_ref::<Function>().expect("handler is callable");
        handler.call0(&JsValue::NULL).expect("handler runs");
    }

    fn handler_removed(webapp: &Object, name: &str) -> bool {
        let handlers = Reflect::get(webapp, &"handlers".into()).expect("handlers");
        let handlers: Object = handlers.dyn_into().expect("handlers object");
        Reflect::get(&handlers, &name.into()).is_ok_and(|value| value.is_undefined())
    }

    fn mounted() -> Owner {
        let _ = any_spawner::Executor::init_wasm_bindgen();
        let owner = Owner::new();
        owner.set();
        owner
    }

    fn close_to(actual: f64, expected: f64) -> bool {
        (actual - expected).abs() < f64::EPSILON
    }

    #[wasm_bindgen_test]
    fn the_hook_reads_the_viewport_on_mount() {
        let _webapp = install_webapp();
        let owner = mounted();
        let snapshot: ViewportState = use_viewport().get();
        assert!(close_to(snapshot.height, 600.0));
        assert!(close_to(snapshot.stable_height, 640.0));
        assert!(snapshot.is_expanded);
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn the_hook_defaults_when_no_webapp_is_installed() {
        let win = window().expect("window");
        let _ = Reflect::set(&win, &"Telegram".into(), &JsValue::UNDEFINED);
        let owner = mounted();
        let snapshot: ViewportState = use_viewport().get();
        assert_eq!(snapshot, ViewportState::default());
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn the_hook_refreshes_when_the_viewport_changes() {
        let webapp = install_webapp();
        let owner = mounted();
        let state = use_viewport();

        let _ = Reflect::set(&webapp, &"viewportHeight".into(), &JsValue::from_f64(321.0));
        fire(&webapp, "viewportChanged");

        assert!(close_to(state.get().height, 321.0));
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn dropping_the_scope_removes_the_subscription() {
        let webapp = install_webapp();
        let owner = mounted();
        let state = use_viewport();
        assert!(close_to(state.get().height, 600.0));

        drop(owner);

        assert!(handler_removed(&webapp, "viewportChanged"));
    }
}
