// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

#![cfg(target_arch = "wasm32")]

use js_sys::{Function, Reflect};
use telegram_webapp_sdk::yew::use_telegram_context;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::window;
use yew::prelude::*;

wasm_bindgen_test_configure!(run_in_browser);

#[component]
fn Probe() -> Html {
    match use_telegram_context().as_ref() {
        Ok(context) => html! {
            <div id="ready">{ format!("auth_date: {}", context.init_data.auth_date) }</div>
        },
        Err(_) => html! { <div id="pending">{ "pending" }</div> }
    }
}

fn pause(millis: i32) -> js_sys::Promise {
    js_sys::Promise::new(&mut |resolve, _reject| {
        let callback = Closure::once_into_js(move || {
            let _ = resolve.call0(&JsValue::NULL);
        });
        let function = callback
            .dyn_ref::<Function>()
            .expect("the callback became a function");
        let _ = window()
            .expect("window")
            .set_timeout_with_callback_and_timeout_and_arguments(
                function,
                millis,
                &js_sys::Array::new()
            );
    })
}

fn mount_probe() -> web_sys::Element {
    let document = window().expect("window").document().expect("document");
    let root = document.create_element("div").expect("root");
    document
        .body()
        .expect("body")
        .append_child(&root)
        .expect("append");
    root
}

#[wasm_bindgen_test(async)]
async fn the_hook_polls_for_a_context_that_never_arrives() {
    let _ = Reflect::set(
        &window().expect("window"),
        &"Telegram".into(),
        &JsValue::UNDEFINED
    );
    let root = mount_probe();

    let handle = yew::Renderer::<Probe>::with_root(root.clone()).render();

    for _ in 0..4 {
        let _ = JsFuture::from(pause(20)).await;
    }

    let text = root.text_content().unwrap_or_default();
    assert!(text.contains("pending"), "unexpected render: {text}");

    handle.destroy();
}
