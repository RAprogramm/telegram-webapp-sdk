// SPDX-FileCopyrightText: 2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

#![cfg(target_arch = "wasm32")]

//! Late-arrival tests for [`use_telegram_context`]. The hook polls with
//! `requestAnimationFrame` while the global [`TelegramContext`] is missing, so
//! this binary mounts the hook *before* initializing the context and keeps it
//! in a separate binary: `TelegramContext` is a `OnceCell` and
//! `wasm-bindgen-test` runs tests in unspecified order.

use js_sys::{Function, Object, Reflect};
use telegram_webapp_sdk::{
    core::{context::TelegramContext, init::init_sdk},
    yew::use_telegram_context
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
use web_sys::window;
use yew::prelude::*;

wasm_bindgen_test_configure!(run_in_browser);

const INIT_DATA: &str = "auth_date=1702234567&hash=f5a9d8c7";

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

fn install_bridge() -> Result<(), JsValue> {
    let win = window().ok_or_else(|| JsValue::from_str("no window"))?;
    let telegram = Object::new();
    let webapp = Object::new();

    Reflect::set(&webapp, &"initData".into(), &JsValue::from_str(INIT_DATA))?;
    Reflect::set(
        &webapp,
        &"themeParams".into(),
        &JsValue::from(Object::new())
    )?;
    Reflect::set(&telegram, &"WebApp".into(), &webapp)?;
    Reflect::set(&win, &"Telegram".into(), &telegram)?;

    Ok(())
}

#[wasm_bindgen_test(async)]
async fn the_hook_picks_up_a_context_initialized_after_mount() {
    Reflect::set(
        &window().expect("window"),
        &"Telegram".into(),
        &JsValue::UNDEFINED
    )
    .expect("the bridge is cleared");
    assert!(
        TelegramContext::get_raw_init_data().is_err(),
        "the context must start uninitialized"
    );

    let document = window().expect("window").document().expect("document");
    let root = document.create_element("div").expect("root");
    document
        .body()
        .expect("body")
        .append_child(&root)
        .expect("append");

    let handle = yew::Renderer::<Probe>::with_root(root.clone()).render();

    for _ in 0..3 {
        let _ = JsFuture::from(pause(20)).await;
    }
    let pending = root.text_content().unwrap_or_default();
    assert!(pending.contains("pending"), "unexpected render: {pending}");

    install_bridge().expect("the bridge is installed");
    init_sdk().expect("the context initializes");

    for _ in 0..6 {
        let _ = JsFuture::from(pause(20)).await;
    }
    let ready = root.text_content().unwrap_or_default();
    assert!(
        ready.contains("auth_date: 1702234567"),
        "unexpected render: {ready}"
    );

    handle.destroy();
}
