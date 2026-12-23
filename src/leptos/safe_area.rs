// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use leptos::prelude::*;
use send_wrapper::SendWrapper;

use crate::webapp::{EventHandle, SafeAreaInset, TelegramWebApp};

/// Snapshot of `Telegram.WebApp` safe-area insets.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct SafeAreaState {
    /// `WebApp.safeAreaInset`.
    pub area:    Option<SafeAreaInset>,
    /// `WebApp.contentSafeAreaInset`.
    pub content: Option<SafeAreaInset>
}

impl SafeAreaState {
    fn snapshot(app: Option<&TelegramWebApp>) -> Self {
        app.map_or_else(Self::default, |app| Self {
            area:    app.safe_area_inset(),
            content: app.content_safe_area_inset()
        })
    }
}

/// Leptos reactive hook over the safe-area insets.
///
/// Updates on both `safeAreaChanged` and `contentSafeAreaChanged`. The
/// subscriptions are removed on scope disposal.
///
/// # Examples
/// ```no_run
/// use leptos::prelude::*;
/// use telegram_webapp_sdk::leptos::use_safe_area;
///
/// #[component]
/// fn TopPadding() -> impl IntoView {
///     let safe = use_safe_area();
///     view! { <div>{ move || safe.get().area.map(|i| i.top).unwrap_or(0.0) }</div> }
/// }
/// ```
#[must_use]
pub fn use_safe_area() -> ReadSignal<SafeAreaState> {
    let app = TelegramWebApp::instance();
    let signal = RwSignal::new(SafeAreaState::snapshot(app.as_ref()));

    if let Some(app) = app {
        let writer = signal;

        let app_area = app.clone();
        let area_handle: Option<EventHandle<dyn FnMut()>> = app
            .on_safe_area_changed(move || {
                writer.set(SafeAreaState::snapshot(Some(&app_area)));
            })
            .ok();

        let app_content = app.clone();
        let content_handle: Option<EventHandle<dyn FnMut()>> = app
            .on_content_safe_area_changed(move || {
                writer.set(SafeAreaState::snapshot(Some(&app_content)));
            })
            .ok();

        let wrapped = SendWrapper::new((area_handle, content_handle));
        on_cleanup(move || {
            drop(wrapped);
        });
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

    use super::{SafeAreaState, use_safe_area};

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

        let inset = Object::new();
        let _ = Reflect::set(&inset, &"top".into(), &JsValue::from_f64(11.0));
        let _ = Reflect::set(&inset, &"bottom".into(), &JsValue::from_f64(22.0));
        let _ = Reflect::set(&inset, &"left".into(), &JsValue::from_f64(0.0));
        let _ = Reflect::set(&inset, &"right".into(), &JsValue::from_f64(0.0));
        let _ = Reflect::set(&webapp, &"safeAreaInset".into(), &inset);

        let content = Object::new();
        let _ = Reflect::set(&content, &"top".into(), &JsValue::from_f64(1.0));
        let _ = Reflect::set(&content, &"bottom".into(), &JsValue::from_f64(2.0));
        let _ = Reflect::set(&content, &"left".into(), &JsValue::from_f64(3.0));
        let _ = Reflect::set(&content, &"right".into(), &JsValue::from_f64(4.0));
        let _ = Reflect::set(&webapp, &"contentSafeAreaInset".into(), &content);

        let _ = Reflect::set(&telegram, &"WebApp".into(), &webapp);
        let _ = Reflect::set(&win, &"Telegram".into(), &telegram);
        webapp
    }

    fn property(webapp: &Object, name: &str) -> Object {
        let value = Reflect::get(webapp, &name.into()).expect("property");
        value.dyn_into().expect("property is an object")
    }

    fn fire(webapp: &Object, name: &str) {
        let handlers = property(webapp, "handlers");
        let handler = Reflect::get(&handlers, &name.into()).expect("handler slot");
        let handler = handler.dyn_ref::<Function>().expect("handler is callable");
        handler.call0(&JsValue::NULL).expect("handler runs");
    }

    fn handler_removed(webapp: &Object, name: &str) -> bool {
        let handlers = property(webapp, "handlers");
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
    fn the_hook_reads_both_insets_on_mount() {
        let _webapp = install_webapp();
        let owner = mounted();
        let snapshot: SafeAreaState = use_safe_area().get();
        assert!(close_to(snapshot.area.map_or(0.0, |area| area.top), 11.0));
        assert!(close_to(
            snapshot.content.map_or(0.0, |area| area.bottom),
            2.0
        ));
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn the_hook_defaults_when_no_webapp_is_installed() {
        let win = window().expect("window");
        let _ = Reflect::set(&win, &"Telegram".into(), &JsValue::UNDEFINED);
        let owner = mounted();
        let snapshot: SafeAreaState = use_safe_area().get();
        assert_eq!(snapshot, SafeAreaState::default());
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn the_hook_refreshes_on_a_safe_area_change() {
        let webapp = install_webapp();
        let owner = mounted();
        let state = use_safe_area();

        let inset = property(&webapp, "safeAreaInset");
        let _ = Reflect::set(&inset, &"top".into(), &JsValue::from_f64(77.0));
        fire(&webapp, "safeAreaChanged");

        assert!(close_to(
            state.get().area.map_or(0.0, |area| area.top),
            77.0
        ));
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn the_hook_refreshes_on_a_content_safe_area_change() {
        let webapp = install_webapp();
        let owner = mounted();
        let state = use_safe_area();

        let content = property(&webapp, "contentSafeAreaInset");
        let _ = Reflect::set(&content, &"bottom".into(), &JsValue::from_f64(33.0));
        fire(&webapp, "contentSafeAreaChanged");

        assert!(close_to(
            state.get().content.map_or(0.0, |area| area.bottom),
            33.0
        ));
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn dropping_the_scope_removes_both_subscriptions() {
        let webapp = install_webapp();
        let owner = mounted();
        let state = use_safe_area();
        assert!(close_to(
            state.get().area.map_or(0.0, |area| area.top),
            11.0
        ));

        drop(owner);

        assert!(handler_removed(&webapp, "safeAreaChanged"));
        assert!(handler_removed(&webapp, "contentSafeAreaChanged"));
    }
}
