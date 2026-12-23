// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use js_sys::{Function, Reflect};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};

use crate::webapp::{
    TelegramWebApp,
    core::{await_one_shot, one_shot_promise},
    types::OpenLinkOptions
};

impl TelegramWebApp {
    /// Call `WebApp.openLink(url)`.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `openLink` or it is not a callable function, when `options` cannot be
    /// serialised into a JS object, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// app.open_link("https://example.com", None).unwrap();
    /// ```
    pub fn open_link(&self, url: &str, options: Option<&OpenLinkOptions>) -> Result<(), JsValue> {
        let f = Reflect::get(&self.inner, &"openLink".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("openLink is not a function"))?;
        match options {
            Some(opts) => {
                let value = to_value(opts).map_err(|err| JsValue::from_str(&err.to_string()))?;
                func.call2(&self.inner, &url.into(), &value)?;
            }
            None => {
                func.call1(&self.inner, &url.into())?;
            }
        }
        Ok(())
    }

    /// Call `WebApp.openTelegramLink(url)`.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `openTelegramLink`, when it is not a callable function, or when the
    /// JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// app.open_telegram_link("https://t.me/telegram").unwrap();
    /// ```
    pub fn open_telegram_link(&self, url: &str) -> Result<(), JsValue> {
        Reflect::get(&self.inner, &"openTelegramLink".into())?
            .dyn_into::<Function>()?
            .call1(&self.inner, &url.into())?;
        Ok(())
    }

    /// Call `WebApp.switchInlineQuery(query, choose_chat_types)`.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// app.switch_inline_query("query", None).unwrap();
    /// ```
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn switch_inline_query(
        &self,
        query: &str,
        choose_chat_types: Option<&JsValue>
    ) -> Result<(), JsValue> {
        let f = Reflect::get(&self.inner, &"switchInlineQuery".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("switchInlineQuery is not a function"))?;
        match choose_chat_types {
            Some(types) => func.call2(&self.inner, &query.into(), types)?,
            None => func.call1(&self.inner, &query.into())?
        };
        Ok(())
    }

    /// Callback variant of [`Self::share_message`].
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn share_message_with_callback<F>(&self, msg_id: &str, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(bool)
    {
        let cb = Closure::once_into_js(move |v: JsValue| {
            callback(v.as_bool().unwrap_or(false));
        });
        let f = Reflect::get(&self.inner, &"shareMessage".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("shareMessage is not a function"))?;
        func.call2(&self.inner, &msg_id.into(), &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.shareMessage`. Resolves with `true` when the
    /// prepared message was sent.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # async fn run() -> Result<(), wasm_bindgen::JsValue> {
    /// let app = TelegramWebApp::try_instance()?;
    /// let sent: bool = app.share_message("id123").await?;
    /// let _ = sent;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn share_message(&self, msg_id: &str) -> Result<bool, JsValue> {
        let webapp = self.inner.clone();
        let msg_id = msg_id.to_owned();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |v: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &v);
            });
            let f = Reflect::get(&webapp, &"shareMessage".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("shareMessage is not a function"))?;
            func.call2(&webapp, &msg_id.into(), &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_bool().unwrap_or(false))
    }

    /// Call `WebApp.shareToStory(media_url, params)`.
    ///
    /// # Examples
    /// ```no_run
    /// # use js_sys::Object;
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// let params = Object::new();
    /// app.share_to_story("https://example.com/image.png", Some(&params.into()))
    ///     .unwrap();
    /// ```
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn share_to_story(
        &self,
        media_url: &str,
        params: Option<&JsValue>
    ) -> Result<(), JsValue> {
        let f = Reflect::get(&self.inner, &"shareToStory".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("shareToStory is not a function"))?;
        match params {
            Some(p) => func.call2(&self.inner, &media_url.into(), p)?,
            None => func.call1(&self.inner, &media_url.into())?
        };
        Ok(())
    }

    /// Callback variant of [`Self::request_chat`] (Bot API 9.6+).
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn request_chat_with_callback<F>(&self, req_id: i32, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(bool)
    {
        let cb = Closure::once_into_js(move |v: JsValue| {
            callback(v.as_bool().unwrap_or(false));
        });
        let f = Reflect::get(&self.inner, &"requestChat".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("requestChat is not a function"))?;
        func.call2(&self.inner, &req_id.into(), &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.requestChat` (Bot API 9.6+). Resolves with
    /// `true` when the user picks a chat, `false` on cancel/failure.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # async fn run() -> Result<(), wasm_bindgen::JsValue> {
    /// let app = TelegramWebApp::try_instance()?;
    /// let sent: bool = app.request_chat(42).await?;
    /// let _ = sent;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails (including when the
    /// running Telegram client predates Bot API 9.6).
    pub async fn request_chat(&self, req_id: i32) -> Result<bool, JsValue> {
        let webapp = self.inner.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |v: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &v);
            });
            let f = Reflect::get(&webapp, &"requestChat".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("requestChat is not a function"))?;
            func.call2(&webapp, &req_id.into(), &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_bool().unwrap_or(false))
    }

    /// Call `WebApp.addToHomeScreen()` and return whether the prompt was shown.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `addToHomeScreen`, when it is not a callable function, or when the
    /// JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// let _shown = app.add_to_home_screen().unwrap();
    /// ```
    pub fn add_to_home_screen(&self) -> Result<bool, JsValue> {
        let f = Reflect::get(&self.inner, &"addToHomeScreen".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("addToHomeScreen is not a function"))?;
        let result = func.call0(&self.inner)?;
        Ok(result.as_bool().unwrap_or(false))
    }

    /// Callback variant of [`Self::check_home_screen_status`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `checkHomeScreenStatus`, when it is not a callable function, or when the
    /// JavaScript call itself throws.
    pub fn check_home_screen_status_with_callback<F>(&self, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(String)
    {
        let cb = Closure::once_into_js(move |status: JsValue| {
            callback(status.as_string().unwrap_or_default());
        });
        let f = Reflect::get(&self.inner, &"checkHomeScreenStatus".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("checkHomeScreenStatus is not a function"))?;
        func.call1(&self.inner, &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.checkHomeScreenStatus`. Resolves with the
    /// status string Telegram returns (e.g. `"added"`, `"missed"`).
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn check_home_screen_status(&self) -> Result<String, JsValue> {
        let webapp = self.inner.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |status: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &status);
            });
            let f = Reflect::get(&webapp, &"checkHomeScreenStatus".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("checkHomeScreenStatus is not a function"))?;
            func.call1(&webapp, &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_string().unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use js_sys::{Array, Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use crate::webapp::{TelegramWebApp, types::OpenLinkOptions};

    wasm_bindgen_test_configure!(run_in_browser);

    /// Builds a fresh `window.Telegram.WebApp` carrying an empty call log.
    fn install_webapp() -> Object {
        let win = window().expect("window");
        let telegram = Object::new();
        let webapp = Object::new();
        Reflect::set(&win, &"Telegram".into(), &telegram).expect("set Telegram");
        Reflect::set(&telegram, &"WebApp".into(), &webapp).expect("set WebApp");
        Reflect::set(&webapp, &"calls".into(), &Array::new().into()).expect("create call log");
        webapp
    }

    /// Installs `method` on `webapp`. Every call is appended to the call log as
    /// `method=[arguments]` and the first argument is stashed on `first`. A
    /// trailing function argument is invoked with `payload`; pass `"null"` when
    /// the method takes no callback.
    fn install_recorder(webapp: &Object, method: &str, payload: &str) {
        let body = format!(
            "this.calls.push('{method}=' + JSON.stringify(Array.from(args)));
             this.first = args[0];
             var last = args[args.length - 1];
             if (typeof last === 'function') last({payload});"
        );
        let function = Function::new_with_args("...args", &body);
        Reflect::set(webapp, &method.into(), &function.into()).expect("install method");
    }

    /// Installs `method` on `webapp` returning `expression` as its result.
    fn install_result_method(webapp: &Object, method: &str, expression: &str) {
        let function = Function::new_with_args("", &format!("return {expression};"));
        Reflect::set(webapp, &method.into(), &function.into()).expect("install method");
    }

    /// Reads back the calls recorded by [`install_recorder`].
    fn calls_of(webapp: &Object) -> Vec<String> {
        let log = Reflect::get(webapp, &"calls".into()).expect("call log");
        let entries = log.dyn_into::<Array>().expect("call log array");
        (0..entries.length())
            .map(|index| entries.get(index).as_string().expect("recorded call"))
            .collect()
    }

    /// Assigns `value` to `property` on `target`.
    fn add_property(target: &Object, property: &str, value: &JsValue) {
        Reflect::set(target, &property.into(), value).expect("set property");
    }

    /// Reads the string stored under `property` on `target`.
    fn string_of(target: &Object, property: &str) -> Option<String> {
        Reflect::get(target, &property.into())
            .expect("property lookup")
            .as_string()
    }

    /// Makes reading `property` on `target` throw instead of returning a value.
    fn add_throwing_getter(target: &Object, property: &str) {
        let descriptor = Object::new();
        let getter = Function::new_with_args("", "throw 'bridge refused the lookup';");
        Reflect::set(&descriptor, &"get".into(), &getter.into()).expect("set getter");
        Reflect::set(&descriptor, &"configurable".into(), &true.into()).expect("set flags");
        Reflect::define_property(target, &property.into(), &descriptor)
            .expect("define throwing getter");
    }

    /// Replaces `method` on `target` with a function that throws `message`.
    fn add_throwing_method(target: &Object, method: &str, message: &str) {
        let thrower = Function::new_with_args("", &format!("throw '{message}';"));
        Reflect::set(target, &method.into(), &thrower.into()).expect("install thrower");
    }

    /// New sink collecting the values a Rust callback received.
    fn new_sink() -> Rc<RefCell<Vec<String>>> {
        Rc::new(RefCell::new(Vec::new()))
    }

    #[wasm_bindgen_test]
    fn open_link_calls_js_without_options() {
        let webapp = install_webapp();
        install_recorder(&webapp, "openLink", "null");
        let app = TelegramWebApp::instance().expect("instance");

        app.open_link("https://example.com", None)
            .expect("openLink");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["openLink=[\"https://example.com\"]"]
        );
        assert_eq!(
            string_of(&webapp, "first").as_deref(),
            Some("https://example.com")
        );
    }

    #[wasm_bindgen_test]
    fn open_link_serialises_the_options() {
        let webapp = install_webapp();
        install_recorder(&webapp, "openLink", "null");
        let app = TelegramWebApp::instance().expect("instance");
        let options = OpenLinkOptions {
            try_instant_view: Some(true),
            try_browser:      Some("chrome".to_owned())
        };

        app.open_link("https://example.com", Some(&options))
            .expect("openLink");

        let expected = concat!(
            "openLink=[\"https://example.com\",",
            "{\"try_instant_view\":true,\"try_browser\":\"chrome\"}]"
        );
        assert_eq!(calls_of(&webapp).as_slice(), [expected]);
    }

    #[wasm_bindgen_test]
    fn open_link_serialises_empty_options_as_an_empty_object() {
        let webapp = install_webapp();
        install_recorder(&webapp, "openLink", "null");
        let app = TelegramWebApp::instance().expect("instance");

        app.open_link("https://example.com", Some(&OpenLinkOptions::default()))
            .expect("openLink");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["openLink=[\"https://example.com\",{}]"]
        );
    }

    #[wasm_bindgen_test]
    fn open_link_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_link("https://example.com", None)
            .expect_err("no openLink");

        assert_eq!(
            err.as_string().as_deref(),
            Some("openLink is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn open_link_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "openLink", &JsValue::from("openLink"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_link("https://example.com", None)
            .expect_err("not callable");

        assert_eq!(
            err.as_string().as_deref(),
            Some("openLink is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn open_link_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "openLink", "link exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_link("https://example.com", None)
            .expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("link exploded"));
    }

    #[wasm_bindgen_test]
    fn open_telegram_link_calls_js_with_the_url() {
        let webapp = install_webapp();
        install_recorder(&webapp, "openTelegramLink", "null");
        let app = TelegramWebApp::instance().expect("instance");

        app.open_telegram_link("https://t.me/telegram")
            .expect("openTelegramLink");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["openTelegramLink=[\"https://t.me/telegram\"]"]
        );
    }

    #[wasm_bindgen_test]
    fn open_telegram_link_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_telegram_link("https://t.me/telegram")
            .expect_err("no openTelegramLink");

        assert!(err.is_undefined());
    }

    #[wasm_bindgen_test]
    fn open_telegram_link_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "openTelegramLink", "telegram link exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_telegram_link("https://t.me/telegram")
            .expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("telegram link exploded"));
    }

    #[wasm_bindgen_test]
    fn switch_inline_query_calls_js_without_chat_types() {
        let webapp = install_webapp();
        install_recorder(&webapp, "switchInlineQuery", "null");
        let app = TelegramWebApp::instance().expect("instance");

        app.switch_inline_query("query", None)
            .expect("switchInlineQuery");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["switchInlineQuery=[\"query\"]"]
        );
    }

    #[wasm_bindgen_test]
    fn switch_inline_query_passes_the_chat_types() {
        let webapp = install_webapp();
        install_recorder(&webapp, "switchInlineQuery", "null");
        let app = TelegramWebApp::instance().expect("instance");
        let types = Array::new();
        types.push(&JsValue::from("private"));
        types.push(&JsValue::from("bot"));

        app.switch_inline_query("query", Some(&types))
            .expect("switchInlineQuery");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["switchInlineQuery=[\"query\",[\"private\",\"bot\"]]"]
        );
    }

    #[wasm_bindgen_test]
    fn switch_inline_query_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .switch_inline_query("query", None)
            .expect_err("no switchInlineQuery");

        assert_eq!(
            err.as_string().as_deref(),
            Some("switchInlineQuery is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn switch_inline_query_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "switchInlineQuery");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .switch_inline_query("query", None)
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    fn share_message_with_callback_reports_the_result() {
        let webapp = install_webapp();
        install_recorder(&webapp, "shareMessage", "true");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.share_message_with_callback("id-7", move |sent| {
            sink.borrow_mut().push(sent.to_string());
        })
        .expect("shareMessage");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["shareMessage=[\"id-7\",null]"]
        );
        assert_eq!(string_of(&webapp, "first").as_deref(), Some("id-7"));
        assert_eq!(received.borrow().as_slice(), ["true"]);
    }

    #[wasm_bindgen_test]
    fn share_message_with_callback_defaults_a_non_boolean_payload() {
        let webapp = install_webapp();
        install_recorder(&webapp, "shareMessage", "1");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.share_message_with_callback("id-7", move |sent| {
            sink.borrow_mut().push(sent.to_string());
        })
        .expect("shareMessage");

        assert_eq!(received.borrow().as_slice(), ["false"]);
    }

    #[wasm_bindgen_test]
    fn share_message_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .share_message_with_callback("id-7", |_| {})
            .expect_err("no shareMessage");

        assert_eq!(
            err.as_string().as_deref(),
            Some("shareMessage is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn share_message_resolves_with_the_result() {
        let webapp = install_webapp();
        install_recorder(&webapp, "shareMessage", "true");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(app.share_message("id-7").await.expect("resolved"));
        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["shareMessage=[\"id-7\",null]"]
        );
    }

    #[wasm_bindgen_test]
    async fn share_message_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .share_message("id-7")
            .await
            .expect_err("no shareMessage");

        assert_eq!(
            err.as_string().as_deref(),
            Some("shareMessage is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn share_message_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "shareMessage", "share exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.share_message("id-7").await.expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("share exploded"));
    }

    #[wasm_bindgen_test]
    fn share_to_story_calls_js_with_params() {
        let webapp = install_webapp();
        install_recorder(&webapp, "shareToStory", "null");
        let app = TelegramWebApp::instance().expect("instance");
        let params = Object::new();
        Reflect::set(&params, &"text".into(), &JsValue::from("hi")).expect("set text");

        app.share_to_story("https://example.com/i.png", Some(&params))
            .expect("shareToStory");

        let expected = concat!(
            "shareToStory=[\"https://example.com/i.png\",",
            "{\"text\":\"hi\"}]"
        );
        assert_eq!(calls_of(&webapp).as_slice(), [expected]);
    }

    #[wasm_bindgen_test]
    fn share_to_story_calls_js_without_params() {
        let webapp = install_webapp();
        install_recorder(&webapp, "shareToStory", "null");
        let app = TelegramWebApp::instance().expect("instance");

        app.share_to_story("https://example.com/i.png", None)
            .expect("shareToStory");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["shareToStory=[\"https://example.com/i.png\"]"]
        );
    }

    #[wasm_bindgen_test]
    fn share_to_story_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "shareToStory", &JsValue::from(0));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .share_to_story("https://example.com/i.png", None)
            .expect_err("not callable");

        assert_eq!(
            err.as_string().as_deref(),
            Some("shareToStory is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn request_chat_with_callback_reports_the_result() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestChat", "true");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.request_chat_with_callback(42, move |sent| {
            sink.borrow_mut().push(sent.to_string());
        })
        .expect("requestChat");

        assert_eq!(calls_of(&webapp).as_slice(), ["requestChat=[42,null]"]);
        assert_eq!(received.borrow().as_slice(), ["true"]);
    }

    #[wasm_bindgen_test]
    fn request_chat_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_chat_with_callback(42, |_| {})
            .expect_err("no requestChat");

        assert_eq!(
            err.as_string().as_deref(),
            Some("requestChat is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn request_chat_with_callback_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "requestChat");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_chat_with_callback(42, |_| {})
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    async fn request_chat_resolves_with_the_result() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestChat", "true");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(app.request_chat(42).await.expect("resolved"));
        assert_eq!(calls_of(&webapp).as_slice(), ["requestChat=[42,null]"]);
    }

    #[wasm_bindgen_test]
    async fn request_chat_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.request_chat(42).await.expect_err("no requestChat");

        assert_eq!(
            err.as_string().as_deref(),
            Some("requestChat is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn request_chat_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "requestChat", "chat exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.request_chat(42).await.expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("chat exploded"));
    }

    #[wasm_bindgen_test]
    fn add_to_home_screen_reports_whether_the_prompt_was_shown() {
        let webapp = install_webapp();
        install_result_method(&webapp, "addToHomeScreen", "true");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(app.add_to_home_screen().expect("addToHomeScreen"));
    }

    #[wasm_bindgen_test]
    fn add_to_home_screen_defaults_a_non_boolean_result() {
        let webapp = install_webapp();
        install_result_method(&webapp, "addToHomeScreen", "'no'");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(!app.add_to_home_screen().expect("addToHomeScreen"));
    }

    #[wasm_bindgen_test]
    fn add_to_home_screen_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.add_to_home_screen().expect_err("no addToHomeScreen");

        assert_eq!(
            err.as_string().as_deref(),
            Some("addToHomeScreen is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn add_to_home_screen_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "addToHomeScreen", "home screen exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.add_to_home_screen().expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("home screen exploded"));
    }

    #[wasm_bindgen_test]
    fn check_home_screen_status_with_callback_reports_the_status() {
        let webapp = install_webapp();
        install_recorder(&webapp, "checkHomeScreenStatus", "'added'");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.check_home_screen_status_with_callback(move |status| {
            sink.borrow_mut().push(status);
        })
        .expect("checkHomeScreenStatus");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["checkHomeScreenStatus=[null]"]
        );
        assert_eq!(received.borrow().as_slice(), ["added"]);
    }

    #[wasm_bindgen_test]
    fn check_home_screen_status_with_callback_defaults_a_non_string_payload() {
        let webapp = install_webapp();
        install_recorder(&webapp, "checkHomeScreenStatus", "7");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.check_home_screen_status_with_callback(move |status| {
            sink.borrow_mut().push(status);
        })
        .expect("checkHomeScreenStatus");

        assert_eq!(received.borrow().as_slice(), [""]);
    }

    #[wasm_bindgen_test]
    fn check_home_screen_status_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .check_home_screen_status_with_callback(|_| {})
            .expect_err("no checkHomeScreenStatus");

        assert_eq!(
            err.as_string().as_deref(),
            Some("checkHomeScreenStatus is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn check_home_screen_status_resolves_with_the_status() {
        let webapp = install_webapp();
        install_recorder(&webapp, "checkHomeScreenStatus", "'missed'");
        let app = TelegramWebApp::instance().expect("instance");

        let status = app.check_home_screen_status().await.expect("resolved");

        assert_eq!(status, "missed");
    }

    #[wasm_bindgen_test]
    async fn check_home_screen_status_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "checkHomeScreenStatus");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .check_home_screen_status()
            .await
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    async fn check_home_screen_status_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "checkHomeScreenStatus", "status exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.check_home_screen_status().await.expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("status exploded"));
    }

    #[wasm_bindgen_test]
    async fn check_home_screen_status_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(
            &webapp,
            "checkHomeScreenStatus",
            &JsValue::from("unavailable")
        );
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .check_home_screen_status()
            .await
            .expect_err("not callable");

        assert_eq!(
            err.as_string().as_deref(),
            Some("checkHomeScreenStatus is not a function")
        );
    }
}
