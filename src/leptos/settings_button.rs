// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

#![expect(
    clippy::empty_enums,
    reason = "leptos #[component] expands to a TypedBuilder with an empty state enum"
)]

use std::cell::RefCell;

use leptos::prelude::*;

use crate::{
    logger,
    webapp::{EventHandle, TelegramWebApp}
};

thread_local! {
    static SETTINGS_BUTTON_HANDLE: RefCell<Option<EventHandle<dyn FnMut()>>> =
        const { RefCell::new(None) };
}

/// Leptos component for the native settings button.
///
/// Drives `WebApp.SettingsButton`: shows/hides it based on the `visible`
/// signal, registers the optional click callback, and cleans both up on
/// unmount.
///
/// # Examples
/// ```no_run
/// use leptos::prelude::*;
/// use telegram_webapp_sdk::leptos::SettingsButton;
///
/// #[component]
/// fn App() -> impl IntoView {
///     let visible = RwSignal::new(true);
///     view! {
///         <SettingsButton
///             visible=visible
///             on_click=move || { web_sys::console::log_1(&"settings".into()); }
///         />
///     }
/// }
/// ```
#[component]
pub fn SettingsButton<F>(
    /// Reactive flag controlling whether the settings button is shown.
    #[prop(into)]
    visible: Signal<bool>,
    /// Optional callback invoked when the settings button is clicked.
    #[prop(optional)]
    on_click: Option<F>
) -> impl IntoView
where
    F: Fn() + Clone + 'static
{
    Effect::new(move |_| {
        if let Some(app) = TelegramWebApp::instance() {
            let result = if visible.get() {
                app.show_settings_button()
            } else {
                app.hide_settings_button()
            };
            if let Err(err) = result {
                logger::error(&format!("SettingsButton visibility toggle failed: {err:?}"));
            }
        }
    });

    if let Some(cb) = on_click
        && let Some(app) = TelegramWebApp::instance()
    {
        match app.set_settings_button_callback(cb) {
            Ok(handle) => SETTINGS_BUTTON_HANDLE.with(|c| {
                *c.borrow_mut() = Some(handle);
            }),
            Err(err) => logger::error(&format!("set_settings_button_callback failed: {err:?}"))
        }
    }

    on_cleanup(move || {
        if let Some(app) = TelegramWebApp::instance() {
            SETTINGS_BUTTON_HANDLE.with(|c| {
                if let Some(handle) = c.borrow_mut().take()
                    && let Err(err) = app.remove_settings_button_callback(handle)
                {
                    logger::error(&format!("remove_settings_button_callback failed: {err:?}"));
                }
            });
            if let Err(err) = app.hide_settings_button() {
                logger::error(&format!("hide_settings_button failed: {err:?}"));
            }
        }
    });

    View::new(())
}

#[cfg(all(test, feature = "leptos"))]
mod tests {
    use js_sys::{Function, Object, Reflect};
    use leptos::prelude::*;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use super::SettingsButton;

    wasm_bindgen_test_configure!(run_in_browser);

    fn install_webapp() -> Object {
        let win = window().expect("window");
        let telegram = Object::new();
        let webapp = Object::new();
        let button = Object::new();
        let show = Function::new_with_args("", "this.calls.push('show');");
        let hide = Function::new_with_args("", "this.calls.push('hide');");
        let on_click = Function::new_with_args("cb", "this.cb = cb;");
        let off_click = Function::new_with_args("", "this.cb = undefined;");
        let _ = Reflect::set(&button, &"show".into(), &show);
        let _ = Reflect::set(&button, &"hide".into(), &hide);
        let _ = Reflect::set(&button, &"onClick".into(), &on_click);
        let _ = Reflect::set(&button, &"offClick".into(), &off_click);
        let _ = Reflect::set(&button, &"calls".into(), &js_sys::Array::new());
        let _ = Reflect::set(&webapp, &"SettingsButton".into(), &button);
        let _ = Reflect::set(&telegram, &"WebApp".into(), &webapp);
        let _ = Reflect::set(&win, &"Telegram".into(), &telegram);
        button
    }

    fn calls(button: &Object) -> Vec<String> {
        Reflect::get(button, &"calls".into())
            .ok()
            .and_then(|value| value.dyn_into::<js_sys::Array>().ok())
            .map_or_else(Vec::new, |array| {
                array.iter().filter_map(|value| value.as_string()).collect()
            })
    }

    fn callback_installed(button: &Object) -> bool {
        Reflect::get(button, &"cb".into()).is_ok_and(|value| !value.is_undefined())
    }

    fn click(button: &Object) {
        let callback = Reflect::get(button, &"cb".into())
            .expect("callback installed")
            .dyn_into::<Function>()
            .expect("callback is callable");
        callback.call0(&JsValue::NULL).expect("callback runs");
    }

    async fn settle() {
        for _ in 0..64 {
            let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&JsValue::NULL))
                .await;
        }
    }

    #[wasm_bindgen_test(async)]
    async fn a_visible_component_shows_the_native_button() {
        let _ = any_spawner::Executor::init_wasm_bindgen();
        let button = install_webapp();
        let owner = Owner::new();
        owner.set();
        let visible = RwSignal::new(true);
        let _view = view! {
            <SettingsButton
                visible=visible
                on_click=move || ()
            />
        };
        settle().await;
        assert_eq!(calls(&button), vec!["show".to_string()]);
        drop(owner);
    }

    #[wasm_bindgen_test(async)]
    async fn a_hidden_component_hides_the_native_button() {
        let _ = any_spawner::Executor::init_wasm_bindgen();
        let button = install_webapp();
        let owner = Owner::new();
        owner.set();
        let visible = RwSignal::new(false);
        let _view = view! {
            <SettingsButton
                visible=visible
                on_click=move || ()
            />
        };
        settle().await;
        assert_eq!(calls(&button), vec!["hide".to_string()]);
        drop(owner);
    }

    #[wasm_bindgen_test(async)]
    async fn a_click_on_the_native_button_emits_the_callback() {
        let _ = any_spawner::Executor::init_wasm_bindgen();
        let button = install_webapp();
        let owner = Owner::new();
        owner.set();
        let visible = RwSignal::new(true);
        let clicked = std::rc::Rc::new(std::cell::Cell::new(false));
        let sink = std::rc::Rc::clone(&clicked);
        let _view = view! {
            <SettingsButton
                visible=visible
                on_click=move || sink.set(true)
            />
        };
        settle().await;
        click(&button);
        assert!(clicked.get());
        drop(owner);
    }

    #[wasm_bindgen_test(async)]
    async fn unmounting_removes_the_callback_and_hides_the_button() {
        let _ = any_spawner::Executor::init_wasm_bindgen();
        let button = install_webapp();
        let owner = Owner::new();
        owner.set();
        let visible = RwSignal::new(true);
        let _view = view! {
            <SettingsButton
                visible=visible
                on_click=move || ()
            />
        };
        settle().await;
        assert_eq!(calls(&button), vec!["show".to_string()]);
        assert!(callback_installed(&button));

        drop(owner);

        assert_eq!(calls(&button), vec!["show".to_string(), "hide".to_string()]);
        assert!(!callback_installed(&button));
    }
}
