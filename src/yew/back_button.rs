// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use std::cell::RefCell;

use yew::prelude::{Callback, Html, Properties, function_component, html, use_effect_with};

use crate::{
    logger,
    webapp::{EventHandle, TelegramWebApp}
};

thread_local! {
    static BACK_BUTTON_HANDLE: RefCell<Option<EventHandle<dyn FnMut()>>> =
        const { RefCell::new(None) };
}

/// Props for [`BackButton`].
#[derive(Properties, PartialEq)]
pub struct BackButtonProps {
    /// Whether the native back button is shown.
    #[prop_or(true)]
    pub visible:  bool,
    /// Click handler.
    #[prop_or_default]
    pub on_click: Callback<()>
}

/// Yew component for the native back button.
///
/// Shows or hides `WebApp.BackButton` based on the `visible` prop and routes
/// clicks through the `on_click` callback. The subscription is removed and the
/// button hidden on unmount.
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::yew::BackButton;
/// use yew::prelude::*;
///
/// #[function_component(App)]
/// fn app() -> Html {
///     let cb = Callback::from(|_| {
///         web_sys::console::log_1(&"back".into());
///     });
///     html! { <BackButton visible={true} on_click={cb} /> }
/// }
/// ```
#[function_component(BackButton)]
pub fn back_button(props: &BackButtonProps) -> Html {
    let visible = props.visible;
    let on_click = props.on_click.clone();

    use_effect_with(visible, move |&v| {
        if let Some(app) = TelegramWebApp::instance() {
            let result = if v {
                app.show_back_button()
            } else {
                app.hide_back_button()
            };
            if let Err(err) = result {
                logger::error(&format!("BackButton visibility toggle failed: {err:?}"));
            }
        }
        || ()
    });

    use_effect_with((), move |()| {
        if let Some(app) = TelegramWebApp::instance() {
            match app.set_back_button_callback(move || on_click.emit(())) {
                Ok(handle) => BACK_BUTTON_HANDLE.with(|c| {
                    *c.borrow_mut() = Some(handle);
                }),
                Err(err) => logger::error(&format!("set_back_button_callback failed: {err:?}"))
            }
        }
        || {
            if let Some(app) = TelegramWebApp::instance() {
                BACK_BUTTON_HANDLE.with(|c| {
                    if let Some(handle) = c.borrow_mut().take()
                        && let Err(err) = app.remove_back_button_callback(handle)
                    {
                        logger::error(&format!("remove_back_button_callback failed: {err:?}"));
                    }
                });
                if let Err(err) = app.hide_back_button() {
                    logger::error(&format!("hide_back_button failed: {err:?}"));
                }
            }
        }
    });

    html! {}
}

#[cfg(all(test, feature = "yew"))]
mod tests {
    use js_sys::{Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use super::*;

    wasm_bindgen_test_configure!(run_in_browser);

    fn install_webapp(with_show: bool, with_click: bool) -> Object {
        let win = window().expect("window");
        let telegram = Object::new();
        let webapp = Object::new();
        let button = Object::new();
        let hide = Function::new_with_args("", "this.calls.push('hide');");
        let _ = Reflect::set(&button, &"hide".into(), &hide);
        if with_show {
            let show = Function::new_with_args("", "this.calls.push('show');");
            let _ = Reflect::set(&button, &"show".into(), &show);
        }
        if with_click {
            let on_click = Function::new_with_args("cb", "this.cb = cb;");
            let off_click = Function::new_with_args("", "this.cb = undefined;");
            let _ = Reflect::set(&button, &"onClick".into(), &on_click);
            let _ = Reflect::set(&button, &"offClick".into(), &off_click);
        }
        let _ = Reflect::set(&button, &"calls".into(), &js_sys::Array::new());
        let _ = Reflect::set(&webapp, &"BackButton".into(), &button);
        let _ = Reflect::set(&telegram, &"WebApp".into(), &webapp);
        let _ = Reflect::set(&win, &"Telegram".into(), &telegram);
        button
    }

    fn calls(object: &Object) -> Vec<String> {
        Reflect::get(object, &"calls".into())
            .ok()
            .and_then(|value| value.dyn_into::<js_sys::Array>().ok())
            .map_or_else(Vec::new, |array| {
                array.iter().filter_map(|value| value.as_string()).collect()
            })
    }

    fn callback_installed(object: &Object) -> bool {
        Reflect::get(object, &"cb".into()).is_ok_and(|value| !value.is_undefined())
    }

    fn render_with(visible: bool, on_click: Callback<()>) -> yew::prelude::AppHandle<BackButton> {
        let document = window().expect("window").document().expect("document");
        let root = document.create_element("div").expect("root");
        document
            .body()
            .expect("body")
            .append_child(&root)
            .expect("append");
        let props = BackButtonProps {
            visible,
            on_click
        };
        yew::Renderer::<BackButton>::with_root_and_props(root, props).render()
    }

    fn render(visible: bool, on_click: Callback<()>) -> Object {
        let button = install_webapp(true, true);
        let _ = render_with(visible, on_click);
        button
    }

    async fn settle() {
        for _ in 0..64 {
            let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&JsValue::NULL))
                .await;
        }
    }

    #[wasm_bindgen_test(async)]
    async fn a_visible_component_shows_the_native_button() {
        let button = render(true, Callback::from(|()| ()));
        settle().await;
        assert_eq!(calls(&button), vec!["show".to_string()]);
    }

    #[wasm_bindgen_test(async)]
    async fn a_hidden_component_hides_the_native_button() {
        let button = render(false, Callback::from(|()| ()));
        settle().await;
        assert_eq!(calls(&button), vec!["hide".to_string()]);
    }

    #[wasm_bindgen_test(async)]
    async fn a_click_on_the_native_button_emits_the_callback() {
        let clicked = std::rc::Rc::new(std::cell::Cell::new(false));
        let sink = std::rc::Rc::clone(&clicked);
        let button = render(true, Callback::from(move |()| sink.set(true)));
        settle().await;

        let callback = Reflect::get(&button, &"cb".into())
            .expect("callback installed")
            .dyn_into::<Function>()
            .expect("callback is callable");
        callback.call0(&JsValue::NULL).expect("callback runs");
        assert!(clicked.get());
    }

    #[wasm_bindgen_test(async)]
    async fn a_native_button_without_show_still_wires_the_click_callback() {
        let button = install_webapp(false, true);
        let _ = render_with(true, Callback::from(|()| ()));
        settle().await;

        assert!(
            calls(&button).is_empty(),
            "unexpected calls: {:?}",
            calls(&button)
        );
        assert!(
            callback_installed(&button),
            "the click callback was not wired"
        );
    }

    #[wasm_bindgen_test(async)]
    async fn a_native_button_without_on_click_leaves_no_callback_installed() {
        let button = install_webapp(true, false);
        let _ = render_with(true, Callback::from(|()| ()));
        settle().await;

        assert_eq!(calls(&button), vec!["show".to_string()]);
        assert!(
            !callback_installed(&button),
            "a callback survived a broken bridge"
        );
    }

    #[wasm_bindgen_test(async)]
    async fn unmounting_removes_the_callback_and_hides_the_button() {
        let button = install_webapp(true, true);
        let handle = render_with(true, Callback::from(|()| ()));
        settle().await;
        assert!(callback_installed(&button));

        handle.destroy();
        settle().await;

        assert_eq!(calls(&button), vec!["show".to_string(), "hide".to_string()]);
        assert!(
            !callback_installed(&button),
            "the callback outlived the component"
        );
    }

    fn install_button(hide_throws: bool, off_click_throws: bool) -> Object {
        let win = window().expect("window");
        let telegram = Object::new();
        let webapp = Object::new();
        let button = Object::new();

        let show = Function::new_with_args("", "this.calls.push('show');");
        let _ = Reflect::set(&button, &"show".into(), &show);

        let hide = if hide_throws {
            Function::new_with_args("", "this.calls.push('hide'); throw new Error('boom');")
        } else {
            Function::new_with_args("", "this.calls.push('hide');")
        };
        let _ = Reflect::set(&button, &"hide".into(), &hide);

        let on_click = Function::new_with_args("cb", "this.cb = cb;");
        let _ = Reflect::set(&button, &"onClick".into(), &on_click);

        let off_click = if off_click_throws {
            Function::new_with_args("", "this.calls.push('offClick'); throw new Error('boom');")
        } else {
            Function::new_with_args("", "this.calls.push('offClick'); this.cb = undefined;")
        };
        let _ = Reflect::set(&button, &"offClick".into(), &off_click);

        let _ = Reflect::set(&button, &"calls".into(), &js_sys::Array::new());
        let _ = Reflect::set(&webapp, &"BackButton".into(), &button);
        let _ = Reflect::set(&telegram, &"WebApp".into(), &webapp);
        let _ = Reflect::set(&win, &"Telegram".into(), &telegram);
        button
    }

    #[wasm_bindgen_test(async)]
    async fn a_missing_bridge_renders_without_touching_anything() {
        let _ = Reflect::set(
            &window().expect("window"),
            &"Telegram".into(),
            &JsValue::UNDEFINED
        );
        let handle = render_with(true, Callback::from(|()| ()));
        settle().await;
        handle.destroy();
        settle().await;
    }

    #[wasm_bindgen_test(async)]
    async fn unmounting_retries_a_callback_that_cannot_be_removed() {
        let button = install_button(false, true);
        let handle = render_with(true, Callback::from(|()| ()));
        settle().await;

        handle.destroy();
        settle().await;

        assert_eq!(
            calls(&button),
            vec![
                "show".to_string(),
                "offClick".to_string(),
                "offClick".to_string(),
                "hide".to_string()
            ]
        );
    }

    #[wasm_bindgen_test(async)]
    async fn unmounting_reports_a_button_that_cannot_be_hidden() {
        let button = install_button(true, false);
        let handle = render_with(true, Callback::from(|()| ()));
        settle().await;

        handle.destroy();
        settle().await;

        assert_eq!(
            calls(&button),
            vec![
                "show".to_string(),
                "offClick".to_string(),
                "hide".to_string()
            ]
        );
    }
}
