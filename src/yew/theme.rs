// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use std::{cell::RefCell, rc::Rc};

use yew::prelude::{hook, use_effect_with, use_state};

use crate::{
    api::theme::get_theme_params,
    core::types::theme_params::TelegramThemeParams,
    webapp::{EventHandle, TelegramWebApp}
};

type HandleSlot = Rc<RefCell<Option<EventHandle<dyn FnMut()>>>>;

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

/// Yew reactive hook over `Telegram.WebApp` theme state.
///
/// Updates on `themeChanged`. The subscription is removed on unmount.
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::yew::use_theme;
/// use yew::prelude::*;
///
/// #[component]
/// fn ThemeBadge() -> Html {
///     let theme = use_theme();
///     html! { <span>{ theme.color_scheme.clone().unwrap_or_default() }</span> }
/// }
/// ```
#[hook]
pub fn use_theme() -> ThemeState {
    let state = use_state(|| ThemeState::snapshot(TelegramWebApp::instance().as_ref()));

    {
        let state = state.clone();
        use_effect_with((), move |()| {
            let stash: HandleSlot = Rc::new(RefCell::new(None));
            if let Some(app) = TelegramWebApp::instance() {
                let app_for_handler = app.clone();
                if let Ok(handle) = app.on_theme_changed(move || {
                    state.set(ThemeState::snapshot(Some(&app_for_handler)));
                }) {
                    *stash.borrow_mut() = Some(handle);
                }
            }
            move || {
                stash.borrow_mut().take();
            }
        });
    }

    (*state).clone()
}

#[cfg(all(test, feature = "yew"))]
mod tests {
    use js_sys::{Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;
    use yew::prelude::{Html, function_component, html};

    use super::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[function_component(ThemeProbe)]
    fn theme_probe() -> Html {
        let state = use_theme();
        html! {
            <p>
                {
                    format!(
                        "{:?}|{:?}",
                        state.color_scheme,
                        state.params.bg_color
                    )
                }
            </p>
        }
    }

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

    fn render() -> (Object, web_sys::Element) {
        let webapp = install_webapp();
        let document = window().expect("window").document().expect("document");
        let root = document.create_element("div").expect("root");
        document
            .body()
            .expect("body")
            .append_child(&root)
            .expect("append");
        yew::Renderer::<ThemeProbe>::with_root(root.clone()).render();
        (webapp, root)
    }

    async fn settle() {
        for _ in 0..64 {
            let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&JsValue::NULL))
                .await;
        }
    }

    fn rendered(root: &web_sys::Element) -> String {
        root.text_content().unwrap_or_default()
    }

    #[wasm_bindgen_test(async)]
    async fn the_hook_reads_the_scheme_and_the_palette_on_mount() {
        let (_webapp, root) = render();
        settle().await;
        let text = rendered(&root);
        assert!(text.contains("Some(\"dark\")"), "unexpected scheme: {text}");
        assert!(
            text.contains("Some(\"#101010\")"),
            "unexpected palette: {text}"
        );
    }

    #[wasm_bindgen_test(async)]
    async fn the_hook_refreshes_when_the_theme_changes() {
        let (webapp, root) = render();
        settle().await;

        let params = Reflect::get(&webapp, &"themeParams".into()).expect("params");
        let params: Object = params.dyn_into().expect("params object");
        let _ = Reflect::set(&params, &"bg_color".into(), &"#202020".into());
        let handlers = Reflect::get(&webapp, &"handlers".into()).expect("handlers");
        let handlers: Object = handlers.dyn_into().expect("handlers object");
        let handler = Reflect::get(&handlers, &"themeChanged".into()).expect("handler slot");
        let handler = handler.dyn_ref::<Function>().expect("handler is callable");
        handler.call0(&JsValue::NULL).expect("handler runs");
        settle().await;

        assert!(
            rendered(&root).contains("Some(\"#202020\")"),
            "state did not refresh"
        );
    }

    #[wasm_bindgen_test(async)]
    async fn the_hook_falls_back_to_a_default_state_without_a_bridge() {
        let win = window().expect("window");
        let _ = Reflect::set(&win, &"Telegram".into(), &JsValue::UNDEFINED);
        let document = win.document().expect("document");
        let root = document.create_element("div").expect("root");
        document
            .body()
            .expect("body")
            .append_child(&root)
            .expect("append");

        let handle = yew::Renderer::<ThemeProbe>::with_root(root.clone()).render();
        settle().await;

        let text = rendered(&root);
        assert_eq!(text, "None|None", "unexpected render: {text}");

        handle.destroy();
        root.remove();
    }
}
