// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use std::{cell::RefCell, rc::Rc};

use yew::prelude::{hook, use_effect_with, use_state};

use crate::webapp::{EventHandle, SafeAreaInset, TelegramWebApp};

type HandleList = Rc<RefCell<Vec<EventHandle<dyn FnMut()>>>>;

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

/// Yew reactive hook over the safe-area insets.
///
/// Updates on both `safeAreaChanged` and `contentSafeAreaChanged`. The
/// subscriptions are removed on unmount.
#[hook]
pub fn use_safe_area() -> SafeAreaState {
    let state = use_state(|| SafeAreaState::snapshot(TelegramWebApp::instance().as_ref()));

    {
        let state = state.clone();
        use_effect_with((), move |()| {
            let stash: HandleList = Rc::new(RefCell::new(Vec::new()));
            if let Some(app) = TelegramWebApp::instance() {
                {
                    let app_for_handler = app.clone();
                    let state_for_handler = state.clone();
                    if let Ok(handle) = app.on_safe_area_changed(move || {
                        state_for_handler.set(SafeAreaState::snapshot(Some(&app_for_handler)));
                    }) {
                        stash.borrow_mut().push(handle);
                    }
                }
                {
                    let app_for_handler = app.clone();
                    if let Ok(handle) = app.on_content_safe_area_changed(move || {
                        state.set(SafeAreaState::snapshot(Some(&app_for_handler)));
                    }) {
                        stash.borrow_mut().push(handle);
                    }
                }
            }
            move || {
                stash.borrow_mut().clear();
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

    #[function_component(SafeAreaProbe)]
    fn safe_area_probe() -> Html {
        let state = use_safe_area();
        html! {
            <p>
                {
                    format!(
                        "{:?}|{:?}",
                        state.area.map(|area| area.top),
                        state.content.map(|area| area.bottom)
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

    fn render() -> (Object, web_sys::Element) {
        let webapp = install_webapp();
        let document = window().expect("window").document().expect("document");
        let root = document.create_element("div").expect("root");
        document
            .body()
            .expect("body")
            .append_child(&root)
            .expect("append");
        yew::Renderer::<SafeAreaProbe>::with_root(root.clone()).render();
        (webapp, root)
    }

    async fn settle() {
        for _ in 0..64 {
            let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&JsValue::NULL))
                .await;
        }
    }

    fn fire(webapp: &Object, name: &str) {
        let handlers = Reflect::get(webapp, &"handlers".into()).expect("handlers");
        let handlers: Object = handlers.dyn_into().expect("handlers object");
        let handler = Reflect::get(&handlers, &name.into()).expect("handler slot");
        let handler = handler.dyn_ref::<Function>().expect("handler is callable");
        handler.call0(&JsValue::NULL).expect("handler runs");
    }

    fn rendered(root: &web_sys::Element) -> String {
        root.text_content().unwrap_or_default()
    }

    #[wasm_bindgen_test(async)]
    async fn the_hook_reads_both_insets_on_mount() {
        let (_webapp, root) = render();
        settle().await;
        let text = rendered(&root);
        assert!(text.contains("Some(11.0)"), "unexpected area: {text}");
        assert!(text.contains("Some(2.0)"), "unexpected content: {text}");
    }

    #[wasm_bindgen_test(async)]
    async fn the_hook_refreshes_on_a_safe_area_change() {
        let (webapp, root) = render();
        settle().await;

        let inset = Reflect::get(&webapp, &"safeAreaInset".into()).expect("inset");
        let inset: Object = inset.dyn_into().expect("inset object");
        let _ = Reflect::set(&inset, &"top".into(), &JsValue::from_f64(77.0));
        fire(&webapp, "safeAreaChanged");
        settle().await;

        assert!(
            rendered(&root).contains("Some(77.0)"),
            "state did not refresh"
        );
    }

    #[wasm_bindgen_test(async)]
    async fn the_hook_refreshes_on_a_content_safe_area_change() {
        let (webapp, root) = render();
        settle().await;

        let content = Reflect::get(&webapp, &"contentSafeAreaInset".into()).expect("content");
        let content: Object = content.dyn_into().expect("content object");
        let _ = Reflect::set(&content, &"bottom".into(), &JsValue::from_f64(33.0));
        fire(&webapp, "contentSafeAreaChanged");
        settle().await;

        assert!(
            rendered(&root).contains("Some(33.0)"),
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

        let handle = yew::Renderer::<SafeAreaProbe>::with_root(root.clone()).render();
        settle().await;

        let text = rendered(&root);
        assert_eq!(text, "None|None", "unexpected render: {text}");

        handle.destroy();
        root.remove();
    }
}
