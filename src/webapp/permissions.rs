// SPDX-FileCopyrightText: 2025-2026 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use js_sys::{Function, Reflect};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};

use crate::{
    core::types::download_file_params::DownloadFileParams,
    webapp::{
        TelegramWebApp,
        core::{await_one_shot, one_shot_promise}
    }
};

impl TelegramWebApp {
    /// Callback variant of [`Self::request_write_access`].
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn request_write_access_with_callback<F>(&self, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(bool)
    {
        let cb = Closure::once_into_js(move |v: JsValue| {
            callback(v.as_bool().unwrap_or(false));
        });
        self.call1("requestWriteAccess", &cb)
    }

    /// Async wrapper over `WebApp.requestWriteAccess`.
    ///
    /// Resolves with `true` when the user grants permission to receive
    /// messages from the bot.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # async fn run() -> Result<(), wasm_bindgen::JsValue> {
    /// let app = TelegramWebApp::try_instance()?;
    /// let granted: bool = app.request_write_access().await?;
    /// let _ = granted;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn request_write_access(&self) -> Result<bool, JsValue> {
        let webapp = self.inner.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |granted: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &granted);
            });
            let f = Reflect::get(&webapp, &"requestWriteAccess".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("requestWriteAccess is not a function"))?;
            func.call1(&webapp, &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_bool().unwrap_or(false))
    }

    /// Callback variant of [`Self::request_emoji_status_access`].
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn request_emoji_status_access_with_callback<F>(&self, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(bool)
    {
        let cb = Closure::once_into_js(move |v: JsValue| {
            callback(v.as_bool().unwrap_or(false));
        });
        let f = Reflect::get(&self.inner, &"requestEmojiStatusAccess".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("requestEmojiStatusAccess is not a function"))?;
        func.call1(&self.inner, &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.requestEmojiStatusAccess`.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn request_emoji_status_access(&self) -> Result<bool, JsValue> {
        let webapp = self.inner.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |granted: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &granted);
            });
            let f = Reflect::get(&webapp, &"requestEmojiStatusAccess".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("requestEmojiStatusAccess is not a function"))?;
            func.call1(&webapp, &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_bool().unwrap_or(false))
    }

    /// Callback variant of [`Self::set_emoji_status`].
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn set_emoji_status_with_callback<F>(
        &self,
        status: &JsValue,
        callback: F
    ) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(bool)
    {
        let cb = Closure::once_into_js(move |v: JsValue| {
            callback(v.as_bool().unwrap_or(false));
        });
        let f = Reflect::get(&self.inner, &"setEmojiStatus".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("setEmojiStatus is not a function"))?;
        func.call2(&self.inner, status, &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.setEmojiStatus`.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn set_emoji_status(&self, status: &JsValue) -> Result<bool, JsValue> {
        let webapp = self.inner.clone();
        let status = status.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |v: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &v);
            });
            let f = Reflect::get(&webapp, &"setEmojiStatus".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("setEmojiStatus is not a function"))?;
            func.call2(&webapp, &status, &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_bool().unwrap_or(false))
    }

    /// Callback variant of [`Self::open_invoice`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `openInvoice`, when it is not a callable function, or when the
    /// JavaScript call itself throws.
    pub fn open_invoice_with_callback<F>(&self, url: &str, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(String)
    {
        let cb = Closure::once_into_js(move |status: JsValue| {
            callback(status.as_string().unwrap_or_default());
        });
        Reflect::get(&self.inner, &"openInvoice".into())?
            .dyn_into::<Function>()?
            .call2(&self.inner, &url.into(), &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.openInvoice`. Resolves with the invoice
    /// status string (`paid`, `cancelled`, `failed`, `pending`).
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn open_invoice(&self, url: &str) -> Result<String, JsValue> {
        let webapp = self.inner.clone();
        let url = url.to_owned();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |status: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &status);
            });
            Reflect::get(&webapp, &"openInvoice".into())?
                .dyn_into::<Function>()?
                .call2(&webapp, &url.into(), &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_string().unwrap_or_default())
    }

    /// Callback variant of [`Self::download_file`].
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails or the parameters
    /// fail to serialize.
    pub fn download_file_with_callback<F>(
        &self,
        params: DownloadFileParams<'_>,
        callback: F
    ) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(String)
    {
        let js_params =
            to_value(&params).map_err(|e| JsValue::from_str(&format!("serialize params: {e}")))?;
        let cb = Closure::once_into_js(move |v: JsValue| {
            callback(v.as_string().unwrap_or_default());
        });
        Reflect::get(&self.inner, &"downloadFile".into())?
            .dyn_into::<Function>()?
            .call2(&self.inner, &js_params, &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.downloadFile`. Resolves with the file id
    /// string that Telegram returns.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails or the parameters
    /// fail to serialize.
    pub async fn download_file(&self, params: DownloadFileParams<'_>) -> Result<String, JsValue> {
        let js_params =
            to_value(&params).map_err(|e| JsValue::from_str(&format!("serialize params: {e}")))?;
        let webapp = self.inner.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |v: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &v);
            });
            Reflect::get(&webapp, &"downloadFile".into())?
                .dyn_into::<Function>()?
                .call2(&webapp, &js_params, &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_string().unwrap_or_default())
    }

    /// Callback variant of [`Self::read_text_from_clipboard`].
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn read_text_from_clipboard_with_callback<F>(&self, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(String)
    {
        let cb = Closure::once_into_js(move |text: JsValue| {
            callback(text.as_string().unwrap_or_default());
        });
        let f = Reflect::get(&self.inner, &"readTextFromClipboard".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("readTextFromClipboard is not a function"))?;
        func.call1(&self.inner, &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.readTextFromClipboard`.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn read_text_from_clipboard(&self) -> Result<String, JsValue> {
        let webapp = self.inner.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |text: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &text);
            });
            let f = Reflect::get(&webapp, &"readTextFromClipboard".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("readTextFromClipboard is not a function"))?;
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

    use crate::{core::types::download_file_params::DownloadFileParams, webapp::TelegramWebApp};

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

    /// Reads back the first argument the installed method received.
    fn first_argument(webapp: &Object) -> Object {
        Reflect::get(webapp, &"first".into())
            .expect("first argument")
            .dyn_into::<Object>()
            .expect("first argument object")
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

    /// Params shared by the `downloadFile` tests.
    fn download_params() -> DownloadFileParams<'static> {
        DownloadFileParams {
            url:       "https://example.com/a.bin",
            file_name: Some("a.bin"),
            mime_type: None
        }
    }

    #[wasm_bindgen_test]
    fn request_write_access_with_callback_reports_the_grant() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestWriteAccess", "true");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.request_write_access_with_callback(move |granted| {
            sink.borrow_mut().push(granted.to_string());
        })
        .expect("requestWriteAccess");

        assert_eq!(calls_of(&webapp).as_slice(), ["requestWriteAccess=[null]"]);
        assert_eq!(received.borrow().as_slice(), ["true"]);
    }

    #[wasm_bindgen_test]
    fn request_write_access_with_callback_defaults_a_non_boolean_payload() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestWriteAccess", "1");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.request_write_access_with_callback(move |granted| {
            sink.borrow_mut().push(granted.to_string());
        })
        .expect("requestWriteAccess");

        assert_eq!(received.borrow().as_slice(), ["false"]);
    }

    #[wasm_bindgen_test]
    fn request_write_access_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_write_access_with_callback(|_| {})
            .expect_err("no requestWriteAccess");

        assert_eq!(err.as_string().as_deref(), Some("not a function"));
    }

    #[wasm_bindgen_test]
    fn request_write_access_with_callback_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "requestWriteAccess", &JsValue::from(42));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_write_access_with_callback(|_| {})
            .expect_err("not callable");

        assert_eq!(err.as_string().as_deref(), Some("not a function"));
    }

    #[wasm_bindgen_test]
    fn request_write_access_with_callback_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "requestWriteAccess", "write access exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_write_access_with_callback(|_| {})
            .expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("write access exploded"));
    }

    #[wasm_bindgen_test]
    fn request_write_access_with_callback_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "requestWriteAccess");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_write_access_with_callback(|_| {})
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    async fn request_write_access_resolves_with_the_grant() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestWriteAccess", "true");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(app.request_write_access().await.expect("resolved"));
        assert_eq!(calls_of(&webapp).as_slice(), ["requestWriteAccess=[null]"]);
    }

    #[wasm_bindgen_test]
    async fn request_write_access_defaults_a_non_boolean_payload() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestWriteAccess", "0");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(!app.request_write_access().await.expect("resolved"));
        assert_eq!(calls_of(&webapp).as_slice(), ["requestWriteAccess=[null]"]);
    }

    #[wasm_bindgen_test]
    async fn request_write_access_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_write_access()
            .await
            .expect_err("no requestWriteAccess");

        assert_eq!(
            err.as_string().as_deref(),
            Some("requestWriteAccess is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn request_write_access_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "requestWriteAccess", "write access exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.request_write_access().await.expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("write access exploded"));
    }

    #[wasm_bindgen_test]
    fn request_emoji_status_access_with_callback_reports_the_grant() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestEmojiStatusAccess", "true");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.request_emoji_status_access_with_callback(move |granted| {
            sink.borrow_mut().push(granted.to_string());
        })
        .expect("requestEmojiStatusAccess");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["requestEmojiStatusAccess=[null]"]
        );
        assert_eq!(received.borrow().as_slice(), ["true"]);
    }

    #[wasm_bindgen_test]
    fn request_emoji_status_access_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_emoji_status_access_with_callback(|_| {})
            .expect_err("no requestEmojiStatusAccess");

        assert_eq!(
            err.as_string().as_deref(),
            Some("requestEmojiStatusAccess is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn request_emoji_status_access_with_callback_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "requestEmojiStatusAccess", &JsValue::from("no"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_emoji_status_access_with_callback(|_| {})
            .expect_err("not callable");

        assert_eq!(
            err.as_string().as_deref(),
            Some("requestEmojiStatusAccess is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn request_emoji_status_access_resolves_with_the_grant() {
        let webapp = install_webapp();
        install_recorder(&webapp, "requestEmojiStatusAccess", "true");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(app.request_emoji_status_access().await.expect("resolved"));
        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["requestEmojiStatusAccess=[null]"]
        );
    }

    #[wasm_bindgen_test]
    async fn request_emoji_status_access_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_emoji_status_access()
            .await
            .expect_err("no requestEmojiStatusAccess");

        assert_eq!(
            err.as_string().as_deref(),
            Some("requestEmojiStatusAccess is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn request_emoji_status_access_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "requestEmojiStatusAccess");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .request_emoji_status_access()
            .await
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    fn set_emoji_status_with_callback_passes_the_status_and_reports_the_result() {
        let webapp = install_webapp();
        install_recorder(&webapp, "setEmojiStatus", "true");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.set_emoji_status_with_callback(&JsValue::from("1f600"), move |ok| {
            sink.borrow_mut().push(ok.to_string());
        })
        .expect("setEmojiStatus");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["setEmojiStatus=[\"1f600\",null]"]
        );
        assert_eq!(string_of(&webapp, "first").as_deref(), Some("1f600"));
        assert_eq!(received.borrow().as_slice(), ["true"]);
    }

    #[wasm_bindgen_test]
    fn set_emoji_status_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .set_emoji_status_with_callback(&JsValue::from("1f600"), |_| {})
            .expect_err("no setEmojiStatus");

        assert_eq!(
            err.as_string().as_deref(),
            Some("setEmojiStatus is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn set_emoji_status_with_callback_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "setEmojiStatus", "status rejected");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .set_emoji_status_with_callback(&JsValue::from("1f600"), |_| {})
            .expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("status rejected"));
    }

    #[wasm_bindgen_test]
    async fn set_emoji_status_resolves_with_the_result() {
        let webapp = install_webapp();
        install_recorder(&webapp, "setEmojiStatus", "true");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(
            app.set_emoji_status(&JsValue::from("1f600"))
                .await
                .expect("resolved")
        );
        assert_eq!(string_of(&webapp, "first").as_deref(), Some("1f600"));
    }

    #[wasm_bindgen_test]
    async fn set_emoji_status_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "setEmojiStatus", &JsValue::from(0));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .set_emoji_status(&JsValue::from("1f600"))
            .await
            .expect_err("not callable");

        assert_eq!(
            err.as_string().as_deref(),
            Some("setEmojiStatus is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn set_emoji_status_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "setEmojiStatus", "status rejected");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .set_emoji_status(&JsValue::from("1f600"))
            .await
            .expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("status rejected"));
    }

    #[wasm_bindgen_test]
    fn open_invoice_with_callback_passes_the_url_and_reports_the_status() {
        let webapp = install_webapp();
        install_recorder(&webapp, "openInvoice", "'paid'");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.open_invoice_with_callback("https://example.com/pay", move |status| {
            sink.borrow_mut().push(status);
        })
        .expect("openInvoice");

        assert_eq!(
            string_of(&webapp, "first").as_deref(),
            Some("https://example.com/pay")
        );
        assert_eq!(received.borrow().as_slice(), ["paid"]);
    }

    #[wasm_bindgen_test]
    fn open_invoice_with_callback_defaults_a_non_string_status() {
        let webapp = install_webapp();
        install_recorder(&webapp, "openInvoice", "3");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.open_invoice_with_callback("https://example.com/pay", move |status| {
            sink.borrow_mut().push(status);
        })
        .expect("openInvoice");

        assert_eq!(received.borrow().as_slice(), [""]);
    }

    #[wasm_bindgen_test]
    fn open_invoice_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_invoice_with_callback("https://example.com/pay", |_| {})
            .expect_err("no openInvoice");

        assert!(err.is_undefined());
    }

    #[wasm_bindgen_test]
    fn open_invoice_with_callback_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "openInvoice");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_invoice_with_callback("https://example.com/pay", |_| {})
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    async fn open_invoice_resolves_with_the_status() {
        let webapp = install_webapp();
        install_recorder(&webapp, "openInvoice", "'cancelled'");
        let app = TelegramWebApp::instance().expect("instance");

        let status = app
            .open_invoice("https://example.com/pay")
            .await
            .expect("resolved");

        assert_eq!(status, "cancelled");
        assert_eq!(
            string_of(&webapp, "first").as_deref(),
            Some("https://example.com/pay")
        );
    }

    #[wasm_bindgen_test]
    async fn open_invoice_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "openInvoice", "invoice exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_invoice("https://example.com/pay")
            .await
            .expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("invoice exploded"));
    }

    #[wasm_bindgen_test]
    async fn open_invoice_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "openInvoice", &JsValue::from("unavailable"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .open_invoice("https://example.com/pay")
            .await
            .expect_err("not callable");

        assert_eq!(err.as_string().as_deref(), Some("unavailable"));
    }

    #[wasm_bindgen_test]
    fn download_file_with_callback_serialises_the_params_and_reports_the_file_id() {
        let webapp = install_webapp();
        install_recorder(&webapp, "downloadFile", "'file-42'");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.download_file_with_callback(download_params(), move |file_id| {
            sink.borrow_mut().push(file_id);
        })
        .expect("downloadFile");

        let params = first_argument(&webapp);
        assert_eq!(
            string_of(&params, "url").as_deref(),
            Some("https://example.com/a.bin")
        );
        assert_eq!(string_of(&params, "file_name").as_deref(), Some("a.bin"));
        assert!(
            Reflect::get(&params, &"mime_type".into())
                .expect("mime_type lookup")
                .is_undefined()
        );
        assert_eq!(received.borrow().as_slice(), ["file-42"]);
    }

    #[wasm_bindgen_test]
    fn download_file_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .download_file_with_callback(download_params(), |_| {})
            .expect_err("no downloadFile");

        assert!(err.is_undefined());
    }

    #[wasm_bindgen_test]
    async fn download_file_serialises_the_params_and_resolves() {
        let webapp = install_webapp();
        install_recorder(&webapp, "downloadFile", "'file-42'");
        let app = TelegramWebApp::instance().expect("instance");

        let file_id = app
            .download_file(download_params())
            .await
            .expect("resolved");

        assert_eq!(file_id, "file-42");
        let params = first_argument(&webapp);
        assert_eq!(
            string_of(&params, "url").as_deref(),
            Some("https://example.com/a.bin")
        );
    }

    #[wasm_bindgen_test]
    async fn download_file_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "downloadFile", "download exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .download_file(download_params())
            .await
            .expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("download exploded"));
    }

    #[wasm_bindgen_test]
    async fn download_file_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "downloadFile", &JsValue::from("unavailable"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .download_file(download_params())
            .await
            .expect_err("not callable");

        assert_eq!(err.as_string().as_deref(), Some("unavailable"));
    }

    #[wasm_bindgen_test]
    fn read_text_from_clipboard_with_callback_reports_the_text() {
        let webapp = install_webapp();
        install_recorder(&webapp, "readTextFromClipboard", "'clipboard text'");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.read_text_from_clipboard_with_callback(move |text| {
            sink.borrow_mut().push(text);
        })
        .expect("readTextFromClipboard");

        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["readTextFromClipboard=[null]"]
        );
        assert_eq!(received.borrow().as_slice(), ["clipboard text"]);
    }

    #[wasm_bindgen_test]
    fn read_text_from_clipboard_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .read_text_from_clipboard_with_callback(|_| {})
            .expect_err("no readTextFromClipboard");

        assert_eq!(
            err.as_string().as_deref(),
            Some("readTextFromClipboard is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn read_text_from_clipboard_with_callback_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "readTextFromClipboard");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .read_text_from_clipboard_with_callback(|_| {})
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    async fn read_text_from_clipboard_resolves_with_the_text() {
        let webapp = install_webapp();
        install_recorder(&webapp, "readTextFromClipboard", "'clipboard text'");
        let app = TelegramWebApp::instance().expect("instance");

        let text = app.read_text_from_clipboard().await.expect("resolved");

        assert_eq!(text, "clipboard text");
    }

    #[wasm_bindgen_test]
    async fn read_text_from_clipboard_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "readTextFromClipboard", &JsValue::NULL);
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .read_text_from_clipboard()
            .await
            .expect_err("not callable");

        assert_eq!(
            err.as_string().as_deref(),
            Some("readTextFromClipboard is not a function")
        );
    }
}
