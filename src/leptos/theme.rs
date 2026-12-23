// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use leptos::prelude::*;
use send_wrapper::SendWrapper;

use crate::{
    api::theme::get_theme_params, core::types::theme_params::TelegramThemeParams,
    webapp::TelegramWebApp
};

/// Snapshot of `Telegram.WebApp` theme state.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct ThemeState {
    /// `"light"` or `"dark"`.
    pub color_scheme: Option<String>,
    /// Parsed theme palette.
    pub params:       TelegramThemeParams
}

impl ThemeState {
    fn snapshot(app: Option<&TelegramWebApp>) -> Self {
        let color_scheme = app.and_then(TelegramWebApp::color_scheme);
        let params = get_theme_params().unwrap_or_default();
        Self {
            color_scheme,
            params
        }
    }
}

/// Leptos reactive hook over `Telegram.WebApp` theme state.
///
/// Updates on `themeChanged`. The subscription is removed on scope disposal.
///
/// # Examples
/// ```no_run
/// use leptos::prelude::*;
/// use telegram_webapp_sdk::leptos::use_theme;
///
/// #[component]
/// fn ThemeBadge() -> impl IntoView {
///     let theme = use_theme();
///     view! { <span>{ move || theme.get().color_scheme.unwrap_or_default() }</span> }
/// }
/// ```
#[must_use]
pub fn use_theme() -> ReadSignal<ThemeState> {
    let app = TelegramWebApp::instance();
    let signal = RwSignal::new(ThemeState::snapshot(app.as_ref()));

    if let Some(app) = app {
        let app_for_handler = app.clone();
        let writer = signal;
        if let Ok(handle) = app.on_theme_changed(move || {
            writer.set(ThemeState::snapshot(Some(&app_for_handler)));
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

    use super::{ThemeState, use_theme};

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
        let _ = Reflect::set(&webapp, &"colorScheme".into(), &"dark".into());

        let params = Object::new();
        let _ = Reflect::set(&params, &"bg_color".into(), &"#101010".into());
        let _ = Reflect::set(&params, &"text_color".into(), &"#f0f0f0".into());
        let _ = Reflect::set(&webapp, &"themeParams".into(), &params);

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

    #[wasm_bindgen_test]
    fn the_hook_reads_the_scheme_and_the_palette_on_mount() {
        let _webapp = install_webapp();
        let owner = mounted();
        let snapshot: ThemeState = use_theme().get();
        assert_eq!(snapshot.color_scheme.as_deref(), Some("dark"));
        assert_eq!(snapshot.params.bg_color.as_deref(), Some("#101010"));
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn the_hook_defaults_when_no_webapp_is_installed() {
        let win = window().expect("window");
        let _ = Reflect::set(&win, &"Telegram".into(), &JsValue::UNDEFINED);
        let owner = mounted();
        let snapshot: ThemeState = use_theme().get();
        assert_eq!(snapshot, ThemeState::default());
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn the_hook_refreshes_when_the_theme_changes() {
        let webapp = install_webapp();
        let owner = mounted();
        let state = use_theme();

        let params = Reflect::get(&webapp, &"themeParams".into()).expect("params");
        let params: Object = params.dyn_into().expect("params object");
        let _ = Reflect::set(&params, &"bg_color".into(), &"#202020".into());
        let _ = Reflect::set(&webapp, &"colorScheme".into(), &"light".into());
        fire(&webapp, "themeChanged");

        let snapshot = state.get();
        assert_eq!(snapshot.color_scheme.as_deref(), Some("light"));
        assert_eq!(snapshot.params.bg_color.as_deref(), Some("#202020"));
        drop(owner);
    }

    #[wasm_bindgen_test]
    fn dropping_the_scope_removes_the_subscription() {
        let webapp = install_webapp();
        let owner = mounted();
        let state = use_theme();
        assert_eq!(state.get().params.bg_color.as_deref(), Some("#101010"));

        drop(owner);

        assert!(handler_removed(&webapp, "themeChanged"));
    }
}
