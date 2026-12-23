// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use yew::prelude::*;

use crate::webapp::{BottomButton as TgBottomButton, TelegramWebApp};

/// Yew component that configures the primary Telegram bottom button.
///
/// The button is shown when the component is mounted and hidden on drop.
/// Text, colors and callback can be customized through [`BottomButtonProps`].
///
/// # Examples
///
/// ```no_run
/// use telegram_webapp_sdk::yew::BottomButton;
/// use yew::prelude::*;
///
/// #[component]
/// fn App() -> Html {
///     let on_click = Callback::from(|_| {});
///     html! { <BottomButton text="OK" color="#000" text_color="#fff" {on_click} /> }
/// }
/// ```
#[component]
pub fn BottomButton(props: &BottomButtonProps) -> Html {
    use_effect_with(props.clone(), |props| {
        if let Some(app) = TelegramWebApp::instance() {
            if let Some(color) = props.color.as_ref() {
                let _ = app.set_bottom_button_color(TgBottomButton::Main, color.as_ref());
            }
            if let Some(text_color) = props.text_color.as_ref() {
                let _ =
                    app.set_bottom_button_text_color(TgBottomButton::Main, text_color.as_ref());
            }
            let _ = app.set_bottom_button_text(TgBottomButton::Main, props.text.as_ref());

            let cb = props.on_click.clone();
            let handle = app
                .set_bottom_button_callback(TgBottomButton::Main, move || cb.emit(()))
                .ok();
            let _ = app.show_bottom_button(TgBottomButton::Main);

            return Box::new(move || {
                if let Some(h) = handle
                    && let Some(app) = TelegramWebApp::instance()
                {
                    let _ = app.remove_bottom_button_callback(h);
                    let _ = app.hide_bottom_button(TgBottomButton::Main);
                }
            }) as Box<dyn FnOnce()>;
        }

        Box::new(|| {}) as Box<dyn FnOnce()>
    });

    Html::default()
}

/// Properties for [`BottomButton`].
#[derive(Properties, PartialEq, Clone)]
pub struct BottomButtonProps {
    /// Button text.
    pub text:       AttrValue,
    /// Background color in hex format.
    #[prop_or_default]
    pub color:      Option<AttrValue>,
    /// Text color in hex format.
    #[prop_or_default]
    pub text_color: Option<AttrValue>,
    /// Callback triggered on button click.
    pub on_click:   Callback<()>
}

#[cfg(all(test, feature = "yew"))]
mod tests {
    use std::rc::Rc;

    use js_sys::{Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use super::*;

    wasm_bindgen_test_configure!(run_in_browser);

    fn setup_webapp() -> Object {
        let win = window().expect("window should be available");
        let telegram = Object::new();
        let webapp = Object::new();
        let _ = Reflect::set(&win, &"Telegram".into(), &telegram);
        let _ = Reflect::set(&telegram, &"WebApp".into(), &webapp);
        webapp
    }

    fn install_main_button(webapp: &Object) -> Object {
        let main = Object::new();
        let calls = js_sys::Array::new();
        let show = Function::new_with_args("", "this.calls.push('show');");
        let hide = Function::new_with_args("", "this.calls.push('hide');");
        let set_text = Function::new_with_args("t", "this.calls.push('text:'+String(t));");
        let set_params =
            Function::new_with_args("p", "this.calls.push('params:'+JSON.stringify(p));");
        let on_click = Function::new_with_args("cb", "this.cb = cb;");
        let off_click = Function::new_with_args("", "this.cb = undefined;");
        let _ = Reflect::set(&main, &"show".into(), &show);
        let _ = Reflect::set(&main, &"hide".into(), &hide);
        let _ = Reflect::set(&main, &"setText".into(), &set_text);
        let _ = Reflect::set(&main, &"setParams".into(), &set_params);
        let _ = Reflect::set(&main, &"onClick".into(), &on_click);
        let _ = Reflect::set(&main, &"offClick".into(), &off_click);
        let _ = Reflect::set(&main, &"calls".into(), &calls);
        let _ = Reflect::set(webapp, &"MainButton".into(), &main);
        main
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

    fn mount(on_click: Callback<()>) -> (web_sys::Element, yew::prelude::AppHandle<BottomButton>) {
        let document = window().expect("window").document().expect("document");
        let root = document.create_element("div").expect("root");
        document
            .body()
            .expect("body")
            .append_child(&root)
            .expect("append");
        let props = BottomButtonProps {
            text: AttrValue::from("Press"),
            color: Some(AttrValue::from("#000000")),
            text_color: Some(AttrValue::from("#ffffff")),
            on_click
        };
        let handle =
            yew::Renderer::<BottomButton>::with_root_and_props(root.clone(), props).render();
        (root, handle)
    }

    async fn settle() {
        for _ in 0..64 {
            let _ = wasm_bindgen_futures::JsFuture::from(js_sys::Promise::resolve(&JsValue::NULL))
                .await;
        }
    }

    #[wasm_bindgen_test(async)]
    async fn renders_and_registers_callback() {
        let webapp = setup_webapp();
        let main = install_main_button(&webapp);

        let clicked = Rc::new(std::cell::Cell::new(false));
        let clicked_clone = Rc::clone(&clicked);
        let (_root, _handle) = mount(Callback::from(move |()| clicked_clone.set(true)));
        settle().await;

        assert_eq!(
            calls(&main),
            vec![
                "params:{\"color\":\"#000000\"}".to_string(),
                "params:{\"text_color\":\"#ffffff\"}".to_string(),
                "text:Press".to_string(),
                "show".to_string()
            ]
        );

        let cb = Reflect::get(&main, &"cb".into())
            .expect("callback installed")
            .dyn_into::<Function>()
            .expect("callback is callable");
        cb.call0(&JsValue::NULL).expect("callback runs");
        assert!(clicked.get());
    }

    #[wasm_bindgen_test(async)]
    async fn unmounting_removes_the_callback_and_hides_the_button() {
        let webapp = setup_webapp();
        let main = install_main_button(&webapp);
        let (_root, handle) = mount(Callback::from(|()| ()));
        settle().await;
        assert!(callback_installed(&main));

        handle.destroy();
        settle().await;

        assert!(
            calls(&main).ends_with(&["hide".to_string()]),
            "unexpected calls: {:?}",
            calls(&main)
        );
        assert!(
            !callback_installed(&main),
            "the callback outlived the component"
        );
    }

    #[wasm_bindgen_test(async)]
    async fn a_missing_bridge_renders_nothing_and_does_not_throw() {
        let _ = Reflect::set(
            &window().expect("window"),
            &"Telegram".into(),
            &JsValue::UNDEFINED
        );
        let (root, _handle) = mount(Callback::from(|()| ()));
        settle().await;

        assert_eq!(root.child_element_count(), 0);
    }
}
