// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use std::{cell::RefCell, rc::Rc};

use yew::prelude::{hook, use_effect_with, use_state};

use crate::webapp::{EventHandle, TelegramWebApp};

type HandleSlot = Rc<RefCell<Option<EventHandle<dyn FnMut()>>>>;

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

/// Yew reactive hook over `Telegram.WebApp` viewport state.
///
/// Starts with an initial snapshot and re-renders the component whenever
/// Telegram fires `viewportChanged`. The subscription is automatically
/// removed when the component unmounts.
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::yew::use_viewport;
/// use yew::prelude::*;
///
/// #[component]
/// fn ViewportBadge() -> Html {
///     let viewport = use_viewport();
///     html! { <span>{ viewport.height }</span> }
/// }
/// ```
#[hook]
pub fn use_viewport() -> ViewportState {
    let state = use_state(|| ViewportState::snapshot(TelegramWebApp::instance().as_ref()));

    {
        let state = state.clone();
        use_effect_with((), move |()| {
            let stash: HandleSlot = Rc::new(RefCell::new(None));
            if let Some(app) = TelegramWebApp::instance() {
                let app_for_handler = app.clone();
                if let Ok(handle) = app.on_viewport_changed(move || {
                    state.set(ViewportState::snapshot(Some(&app_for_handler)));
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

    #[function_component(ViewportProbe)]
    fn viewport_probe() -> Html {
        let state = use_viewport();
        html! {
            <p>
                {
                    format!(
                        "{:?}|{:?}|{}",
                        state.height,
                        state.stable_height,
                        state.is_expanded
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

    fn render() -> (Object, web_sys::Element) {
        let webapp = install_webapp();
        let document = window().expect("window").document().expect("document");
        let root = document.create_element("div").expect("root");
        document
            .body()
            .expect("body")
            .append_child(&root)
            .expect("append");
        yew::Renderer::<ViewportProbe>::with_root(root.clone()).render();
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
    async fn the_hook_reads_the_viewport_on_mount() {
        let (_webapp, root) = render();
        settle().await;
        let text = rendered(&root);
        assert!(text.contains("600.0"), "unexpected height: {text}");
        assert!(text.contains("640.0"), "unexpected stable height: {text}");
        assert!(text.contains("true"), "unexpected expanded flag: {text}");
    }

    #[wasm_bindgen_test(async)]
    async fn the_hook_refreshes_when_the_viewport_changes() {
        let (webapp, root) = render();
        settle().await;

        let _ = Reflect::set(&webapp, &"viewportHeight".into(), &JsValue::from_f64(321.0));
        let handlers = Reflect::get(&webapp, &"handlers".into()).expect("handlers");
        let handlers: Object = handlers.dyn_into().expect("handlers object");
        let handler = Reflect::get(&handlers, &"viewportChanged".into()).expect("handler slot");
        let handler = handler.dyn_ref::<Function>().expect("handler is callable");
        handler.call0(&JsValue::NULL).expect("handler runs");
        settle().await;

        assert!(rendered(&root).contains("321.0"), "state did not refresh");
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

        let handle = yew::Renderer::<ViewportProbe>::with_root(root.clone()).render();
        settle().await;

        let text = rendered(&root);
        assert_eq!(text, "0.0|0.0|false", "unexpected render: {text}");

        handle.destroy();
        root.remove();
    }
}
