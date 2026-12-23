// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use js_sys::{Function, Object, Reflect};
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};

use crate::webapp::{
    TelegramWebApp,
    core::{await_one_shot, one_shot_promise}
};

impl TelegramWebApp {
    /// Call `WebApp.showAlert(message)`.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn show_alert(&self, msg: &str) -> Result<(), JsValue> {
        self.call1("showAlert", &msg.into())
    }

    /// Callback variant of [`Self::show_confirm`].
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn show_confirm_with_callback<F>(&self, msg: &str, on_confirm: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(bool)
    {
        let cb = Closure::once_into_js(move |v: JsValue| {
            on_confirm(v.as_bool().unwrap_or(false));
        });
        let f = Reflect::get(&self.inner, &"showConfirm".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("showConfirm is not a function"))?;
        func.call2(&self.inner, &msg.into(), &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.showConfirm`. Resolves with the user's
    /// boolean answer.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn show_confirm(&self, msg: &str) -> Result<bool, JsValue> {
        let webapp = self.inner.clone();
        let msg = msg.to_owned();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |v: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &v);
            });
            let f = Reflect::get(&webapp, &"showConfirm".into())?;
            let func = f
                .dyn_ref::<Function>()
                .ok_or_else(|| JsValue::from_str("showConfirm is not a function"))?;
            func.call2(&webapp, &msg.into(), &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_bool().unwrap_or(false))
    }

    /// Call `WebApp.showPopup(params, callback)`.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `showPopup`, when it is not a callable function, or when the JavaScript
    /// call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// # use js_sys::Object;
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// let params = Object::new();
    /// app.show_popup_with_callback(&params.into(), |id| {
    ///     let _ = id;
    /// })
    /// .unwrap();
    /// ```
    /// Callback variant of [`Self::show_popup`].
    pub fn show_popup_with_callback<F>(&self, params: &JsValue, callback: F) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(String)
    {
        let cb = Closure::once_into_js(move |id: JsValue| {
            callback(id.as_string().unwrap_or_default());
        });
        Reflect::get(&self.inner, &"showPopup".into())?
            .dyn_into::<Function>()?
            .call2(&self.inner, params, &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.showPopup`. Resolves with the id of the
    /// button the user pressed, or an empty string if the popup was dismissed.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn show_popup(&self, params: &JsValue) -> Result<String, JsValue> {
        let webapp = self.inner.clone();
        let params = params.clone();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |id: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &id);
            });
            Reflect::get(&webapp, &"showPopup".into())?
                .dyn_into::<Function>()?
                .call2(&webapp, &params, &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_string().unwrap_or_default())
    }

    /// Call `WebApp.showScanQrPopup({ text }, callback)`.
    ///
    /// The text is shown above the scanner viewport. Pass an empty string to
    /// open the scanner without a caption.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `showScanQrPopup`, when it is not a callable function, or when the
    /// JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// app.show_scan_qr_popup_with_callback("Scan", |text| {
    ///     let _ = text;
    /// })
    /// .unwrap();
    /// ```
    /// Callback variant of [`Self::show_scan_qr_popup`].
    pub fn show_scan_qr_popup_with_callback<F>(
        &self,
        text: &str,
        callback: F
    ) -> Result<(), JsValue>
    where
        F: 'static + FnOnce(String)
    {
        let cb = Closure::once_into_js(move |value: JsValue| {
            callback(value.as_string().unwrap_or_default());
        });
        let params = Object::new();
        Reflect::set(&params, &"text".into(), &text.into())?;
        Reflect::get(&self.inner, &"showScanQrPopup".into())?
            .dyn_into::<Function>()?
            .call2(&self.inner, &params, &cb)?;
        Ok(())
    }

    /// Async wrapper over `WebApp.showScanQrPopup`. Resolves with the scanned
    /// text. Pass an empty `text` to open the scanner without a caption.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub async fn show_scan_qr_popup(&self, text: &str) -> Result<String, JsValue> {
        let webapp = self.inner.clone();
        let text = text.to_owned();
        let promise = one_shot_promise(move |resolve, _reject| {
            let cb = Closure::once_into_js(move |value: JsValue| {
                let _ = resolve.call1(&JsValue::NULL, &value);
            });
            let params = Object::new();
            Reflect::set(&params, &"text".into(), &text.into())?;
            Reflect::get(&webapp, &"showScanQrPopup".into())?
                .dyn_into::<Function>()?
                .call2(&webapp, &params, &cb)?;
            Ok(())
        });
        let value = await_one_shot(promise).await?;
        Ok(value.as_string().unwrap_or_default())
    }

    /// Call `WebApp.closeScanQrPopup()`.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `Telegram.WebApp` does not expose
    /// `closeScanQrPopup`, when it is not a callable function, or when the
    /// JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// app.close_scan_qr_popup().unwrap();
    /// ```
    pub fn close_scan_qr_popup(&self) -> Result<(), JsValue> {
        Reflect::get(&self.inner, &"closeScanQrPopup".into())?
            .dyn_into::<Function>()?
            .call0(&self.inner)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use js_sys::{Array, Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use crate::webapp::TelegramWebApp;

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

    fn setup_webapp() -> Object {
        let win = window().expect("window");
        let telegram = Object::new();
        let webapp = Object::new();
        let _ = Reflect::set(&win, &"Telegram".into(), &telegram);
        let _ = Reflect::set(&telegram, &"WebApp".into(), &webapp);
        webapp
    }

    #[wasm_bindgen_test]
    #[allow(dead_code, clippy::unused_unit)]
    fn show_scan_qr_popup_passes_params_as_object_with_text() {
        let webapp = setup_webapp();
        let capture = Function::new_with_args("params, _cb", "this.captured_params = params;");
        let _ = Reflect::set(&webapp, &"showScanQrPopup".into(), &capture);

        let app = TelegramWebApp::instance().expect("instance");
        app.show_scan_qr_popup_with_callback("Scan", |_| {})
            .expect("ok");

        let params = Reflect::get(&webapp, &"captured_params".into()).expect("captured");
        assert!(!params.is_undefined(), "scan params must be an object");
        let text = Reflect::get(&params, &"text".into())
            .expect("text field")
            .as_string();
        assert_eq!(text.as_deref(), Some("Scan"));
    }

    #[wasm_bindgen_test]
    #[allow(dead_code, clippy::unused_unit)]
    fn show_alert_passes_message() {
        let webapp = setup_webapp();
        let capture = Function::new_with_args("msg", "this.captured_alert = msg;");
        let _ = Reflect::set(&webapp, &"showAlert".into(), &capture);

        let app = TelegramWebApp::instance().expect("instance");
        app.show_alert("Heads up").expect("ok");

        assert_eq!(
            Reflect::get(&webapp, &"captured_alert".into())
                .unwrap()
                .as_string()
                .as_deref(),
            Some("Heads up")
        );
    }

    #[wasm_bindgen_test]
    #[allow(dead_code, clippy::unused_unit)]
    fn show_confirm_passes_message_and_routes_boolean_back() {
        let webapp = setup_webapp();
        let invoke = Function::new_with_args("msg, cb", "this.captured_confirm = msg; cb(true);");
        let _ = Reflect::set(&webapp, &"showConfirm".into(), &invoke);

        let app = TelegramWebApp::instance().expect("instance");
        let received = std::rc::Rc::new(std::cell::Cell::new(false));
        let received_ref = received.clone();
        app.show_confirm_with_callback("Proceed?", move |ok| received_ref.set(ok))
            .expect("ok");

        assert_eq!(
            Reflect::get(&webapp, &"captured_confirm".into())
                .unwrap()
                .as_string()
                .as_deref(),
            Some("Proceed?")
        );
        assert!(received.get());
    }

    #[wasm_bindgen_test]
    #[allow(dead_code, clippy::unused_unit)]
    fn close_scan_qr_popup_calls_js() {
        let webapp = setup_webapp();
        let called = std::rc::Rc::new(std::cell::Cell::new(false));
        let called_ref = called.clone();
        let close =
            wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || called_ref.set(true));
        let _ = Reflect::set(
            &webapp,
            &"closeScanQrPopup".into(),
            wasm_bindgen::JsCast::unchecked_ref::<Function>(close.as_ref())
        );
        close.forget();

        let app = TelegramWebApp::instance().expect("instance");
        app.close_scan_qr_popup().expect("ok");
        assert!(called.get());
    }

    #[wasm_bindgen_test]
    #[allow(dead_code, clippy::unused_unit)]
    fn show_scan_qr_popup_callback_receives_scanned_text() {
        let webapp = setup_webapp();
        // Synchronously invoke the callback with a scanned value so we can
        // observe it without scheduling.
        let invoke = Function::new_with_args("_params, cb", "cb('payload');");
        let _ = Reflect::set(&webapp, &"showScanQrPopup".into(), &invoke);

        let app = TelegramWebApp::instance().expect("instance");
        let captured = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let captured_ref = captured.clone();
        app.show_scan_qr_popup_with_callback("", move |t| {
            *captured_ref.borrow_mut() = t;
        })
        .expect("ok");

        assert_eq!(captured.borrow().as_str(), "payload");
        let _ = JsValue::null();
    }

    #[wasm_bindgen_test]
    fn show_scan_qr_popup_with_callback_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "showScanQrPopup", &JsValue::from("unavailable"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_scan_qr_popup_with_callback("Scan", |_| {})
            .expect_err("not callable");

        assert_eq!(err.as_string().as_deref(), Some("unavailable"));
    }

    #[wasm_bindgen_test]
    fn show_alert_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.show_alert("Heads up").expect_err("no showAlert");

        assert_eq!(err.as_string().as_deref(), Some("not a function"));
    }

    #[wasm_bindgen_test]
    fn show_alert_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "showAlert", "alert exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.show_alert("Heads up").expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("alert exploded"));
    }

    #[wasm_bindgen_test]
    fn show_confirm_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_confirm_with_callback("Proceed?", |_| {})
            .expect_err("no showConfirm");

        assert_eq!(
            err.as_string().as_deref(),
            Some("showConfirm is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn show_confirm_with_callback_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "showConfirm", &JsValue::from("unavailable"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_confirm_with_callback("Proceed?", |_| {})
            .expect_err("not callable");

        assert_eq!(
            err.as_string().as_deref(),
            Some("showConfirm is not a function")
        );
    }

    #[wasm_bindgen_test]
    fn show_confirm_with_callback_defaults_a_non_boolean_payload() {
        let webapp = install_webapp();
        install_recorder(&webapp, "showConfirm", "1");
        let app = TelegramWebApp::instance().expect("instance");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.show_confirm_with_callback("Proceed?", move |ok| {
            sink.borrow_mut().push(ok.to_string());
        })
        .expect("showConfirm");

        assert_eq!(received.borrow().as_slice(), ["false"]);
    }

    #[wasm_bindgen_test]
    async fn show_confirm_resolves_with_the_answer() {
        let webapp = install_webapp();
        install_recorder(&webapp, "showConfirm", "true");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(app.show_confirm("Proceed?").await.expect("resolved"));
        assert_eq!(
            calls_of(&webapp).as_slice(),
            ["showConfirm=[\"Proceed?\",null]"]
        );
    }

    #[wasm_bindgen_test]
    async fn show_confirm_defaults_a_non_boolean_answer() {
        let webapp = install_webapp();
        install_recorder(&webapp, "showConfirm", "0");
        let app = TelegramWebApp::instance().expect("instance");

        assert!(!app.show_confirm("Proceed?").await.expect("resolved"));
    }

    #[wasm_bindgen_test]
    async fn show_confirm_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_confirm("Proceed?")
            .await
            .expect_err("no showConfirm");

        assert_eq!(
            err.as_string().as_deref(),
            Some("showConfirm is not a function")
        );
    }

    #[wasm_bindgen_test]
    async fn show_confirm_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "showConfirm");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_confirm("Proceed?")
            .await
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    fn show_popup_with_callback_passes_the_params_and_reports_the_button() {
        let webapp = install_webapp();
        install_recorder(&webapp, "showPopup", "'close'");
        let app = TelegramWebApp::instance().expect("instance");
        let params = Object::new();
        Reflect::set(&params, &"title".into(), &JsValue::from("Hi")).expect("set title");
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.show_popup_with_callback(&params, move |id| sink.borrow_mut().push(id))
            .expect("showPopup");

        let forwarded = first_argument(&webapp);
        assert_eq!(string_of(&forwarded, "title").as_deref(), Some("Hi"));
        assert_eq!(received.borrow().as_slice(), ["close"]);
    }

    #[wasm_bindgen_test]
    fn show_popup_with_callback_defaults_a_non_string_id() {
        let webapp = install_webapp();
        install_recorder(&webapp, "showPopup", "7");
        let app = TelegramWebApp::instance().expect("instance");
        let params = Object::new();
        let received = new_sink();
        let sink = Rc::clone(&received);

        app.show_popup_with_callback(&params, move |id| sink.borrow_mut().push(id))
            .expect("showPopup");

        assert_eq!(received.borrow().as_slice(), [""]);
    }

    #[wasm_bindgen_test]
    fn show_popup_with_callback_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_popup_with_callback(&Object::new(), |_| {})
            .expect_err("no showPopup");

        assert!(err.is_undefined());
    }

    #[wasm_bindgen_test]
    fn show_popup_with_callback_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        add_property(&webapp, "showPopup", &JsValue::from("unavailable"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_popup_with_callback(&Object::new(), |_| {})
            .expect_err("not callable");

        assert_eq!(err.as_string().as_deref(), Some("unavailable"));
    }

    #[wasm_bindgen_test]
    async fn show_popup_resolves_with_the_pressed_button() {
        let webapp = install_webapp();
        install_recorder(&webapp, "showPopup", "'ok'");
        let app = TelegramWebApp::instance().expect("instance");
        let params = Object::new();
        Reflect::set(&params, &"title".into(), &JsValue::from("Hi")).expect("set title");

        let id = app.show_popup(&params).await.expect("resolved");

        assert_eq!(id, "ok");
        let forwarded = first_argument(&webapp);
        assert_eq!(string_of(&forwarded, "title").as_deref(), Some("Hi"));
    }

    #[wasm_bindgen_test]
    async fn show_popup_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_popup(&Object::new())
            .await
            .expect_err("no showPopup");

        assert!(err.is_undefined());
    }

    #[wasm_bindgen_test]
    async fn show_popup_reports_a_failed_lookup() {
        let webapp = install_webapp();
        add_throwing_getter(&webapp, "showPopup");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_popup(&Object::new())
            .await
            .expect_err("getter throws");

        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    async fn show_scan_qr_popup_passes_the_caption_and_resolves() {
        let webapp = install_webapp();
        install_recorder(&webapp, "showScanQrPopup", "'scanned'");
        let app = TelegramWebApp::instance().expect("instance");

        let text = app.show_scan_qr_popup("Scan").await.expect("resolved");

        assert_eq!(text, "scanned");
        let params = first_argument(&webapp);
        assert_eq!(string_of(&params, "text").as_deref(), Some("Scan"));
    }

    #[wasm_bindgen_test]
    async fn show_scan_qr_popup_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_scan_qr_popup("Scan")
            .await
            .expect_err("no showScanQrPopup");

        assert!(err.is_undefined());
    }

    #[wasm_bindgen_test]
    async fn show_scan_qr_popup_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "showScanQrPopup", "scanner exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.show_scan_qr_popup("Scan").await.expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("scanner exploded"));
    }

    #[wasm_bindgen_test]
    fn close_scan_qr_popup_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.close_scan_qr_popup().expect_err("no closeScanQrPopup");

        assert!(err.is_undefined());
    }

    #[wasm_bindgen_test]
    fn close_scan_qr_popup_reports_a_throwing_call() {
        let webapp = install_webapp();
        add_throwing_method(&webapp, "closeScanQrPopup", "close exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.close_scan_qr_popup().expect_err("throws");

        assert_eq!(err.as_string().as_deref(), Some("close exploded"));
    }
}
