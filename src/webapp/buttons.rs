// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use js_sys::{Function, Object, Reflect};
use serde_wasm_bindgen::to_value;
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};

use crate::{
    logger,
    webapp::{
        TelegramWebApp,
        types::{
            BottomButton, BottomButtonParams, EventHandle, SecondaryButtonParams,
            SecondaryButtonPosition
        }
    }
};

impl TelegramWebApp {
    // === Internal bottom button helpers ===

    pub(super) fn bottom_button_object(&self, button: BottomButton) -> Result<Object, JsValue> {
        let name = button.js_name();
        Reflect::get(&self.inner, &name.into())
            .inspect_err(|_| logger::error(&format!("{name} not available")))?
            .dyn_into::<Object>()
            .inspect_err(|_| logger::error(&format!("{name} is not an object")))
    }

    pub(super) fn bottom_button_method(
        &self,
        button: BottomButton,
        method: &str,
        arg: Option<&JsValue>
    ) -> Result<(), JsValue> {
        let name = button.js_name();
        let btn = self.bottom_button_object(button)?;
        let f = Reflect::get(&btn, &method.into())
            .inspect_err(|_| logger::error(&format!("{name}.{method} not available")))?;
        let func = f.dyn_ref::<Function>().ok_or_else(|| {
            logger::error(&format!("{name}.{method} is not a function"));
            JsValue::from_str("not a function")
        })?;
        let result = arg.map_or_else(|| func.call0(&btn), |v| func.call1(&btn, v));
        result.inspect_err(|_| logger::error(&format!("{name}.{method} call failed")))?;
        Ok(())
    }

    pub(super) fn bottom_button_property(
        &self,
        button: BottomButton,
        property: &str
    ) -> Option<JsValue> {
        self.bottom_button_object(button)
            .ok()
            .and_then(|object| Reflect::get(&object, &property.into()).ok())
    }

    // === Bottom button operations ===

    /// Call `WebApp.MainButton.show()` or `WebApp.SecondaryButton.show()`.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn show_bottom_button(&self, button: BottomButton) -> Result<(), JsValue> {
        self.bottom_button_method(button, "show", None)
    }

    /// Hide a bottom button.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn hide_bottom_button(&self, button: BottomButton) -> Result<(), JsValue> {
        self.bottom_button_method(button, "hide", None)
    }

    /// Set bottom button text.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn set_bottom_button_text(&self, button: BottomButton, text: &str) -> Result<(), JsValue> {
        self.bottom_button_method(button, "setText", Some(&text.into()))
    }

    /// Set bottom button color.
    ///
    /// The bridge has no `setColor` method: the color is applied through
    /// `setParams({ color })`, which validates the `#RRGGBB` format and
    /// throws `WebAppBottomButtonParamInvalid` for a malformed value.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::{TelegramWebApp, BottomButton};
    /// # let app = TelegramWebApp::instance().unwrap();
    /// let _ = app.set_bottom_button_color(BottomButton::Main, "#ff0000");
    /// ```
    pub fn set_bottom_button_color(
        &self,
        button: BottomButton,
        color: &str
    ) -> Result<(), JsValue> {
        self.set_bottom_button_params(
            button,
            &BottomButtonParams {
                color: Some(color),
                ..Default::default()
            }
        )
    }

    /// Set bottom button text color.
    ///
    /// The bridge has no `setTextColor` method: the color is applied through
    /// `setParams({ text_color })`, which validates the `#RRGGBB` format and
    /// throws `WebAppBottomButtonParamInvalid` for a malformed value.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::{TelegramWebApp, BottomButton};
    /// # let app = TelegramWebApp::instance().unwrap();
    /// let _ = app.set_bottom_button_text_color(BottomButton::Main, "#ffffff");
    /// ```
    pub fn set_bottom_button_text_color(
        &self,
        button: BottomButton,
        color: &str
    ) -> Result<(), JsValue> {
        self.set_bottom_button_params(
            button,
            &BottomButtonParams {
                text_color: Some(color),
                ..Default::default()
            }
        )
    }

    /// Set custom emoji icon for a bottom button (Bot API 9.5+).
    ///
    /// Sets the custom emoji ID to be displayed as an icon on the button.
    /// Use an empty string to remove the icon.
    ///
    /// # Arguments
    /// * `button` - The button to update (Main or Secondary)
    /// * `icon_id` - The custom emoji ID (e.g., "123456789")
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.set_bottom_button_icon_custom_emoji_id(BottomButton::Main, "123456789");
    /// }
    /// ```
    pub fn set_bottom_button_icon_custom_emoji_id(
        &self,
        button: BottomButton,
        icon_id: &str
    ) -> Result<(), JsValue> {
        self.bottom_button_method(button, "setIconCustomEmojiId", Some(&icon_id.into()))
    }

    /// Enable a bottom button, allowing user interaction.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.enable_bottom_button(BottomButton::Main);
    /// }
    /// ```
    pub fn enable_bottom_button(&self, button: BottomButton) -> Result<(), JsValue> {
        self.bottom_button_method(button, "enable", None)
    }

    /// Disable a bottom button, preventing user interaction.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.disable_bottom_button(BottomButton::Main);
    /// }
    /// ```
    pub fn disable_bottom_button(&self, button: BottomButton) -> Result<(), JsValue> {
        self.bottom_button_method(button, "disable", None)
    }

    /// Show the circular loading indicator on a bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.show_bottom_button_progress(BottomButton::Main, false);
    /// }
    /// ```
    pub fn show_bottom_button_progress(
        &self,
        button: BottomButton,
        leave_active: bool
    ) -> Result<(), JsValue> {
        let leave_active = JsValue::from_bool(leave_active);
        self.bottom_button_method(button, "showProgress", Some(&leave_active))
    }

    /// Hide the loading indicator on a bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.hide_bottom_button_progress(BottomButton::Main);
    /// }
    /// ```
    pub fn hide_bottom_button_progress(&self, button: BottomButton) -> Result<(), JsValue> {
        self.bottom_button_method(button, "hideProgress", None)
    }

    /// Returns whether the specified bottom button is currently visible.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.is_bottom_button_visible(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn is_bottom_button_visible(&self, button: BottomButton) -> bool {
        self.bottom_button_property(button, "isVisible")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// Returns whether the specified bottom button is active (enabled).
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.is_bottom_button_active(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn is_bottom_button_active(&self, button: BottomButton) -> bool {
        self.bottom_button_property(button, "isActive")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// Returns whether the progress indicator is visible on the button.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.is_bottom_button_progress_visible(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn is_bottom_button_progress_visible(&self, button: BottomButton) -> bool {
        self.bottom_button_property(button, "isProgressVisible")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// Returns the current text displayed on the button.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.bottom_button_text(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn bottom_button_text(&self, button: BottomButton) -> Option<String> {
        self.bottom_button_property(button, "text")?.as_string()
    }

    /// Returns the current custom emoji icon ID of the button (Bot API 9.5+).
    ///
    /// # Arguments
    /// * `button` - The button to query (Main or Secondary)
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     if let Some(icon_id) = app.bottom_button_icon_custom_emoji_id(BottomButton::Main) {
    ///         println!("Icon ID: {}", icon_id);
    ///     }
    /// }
    /// ```
    #[must_use]
    pub fn bottom_button_icon_custom_emoji_id(&self, button: BottomButton) -> Option<String> {
        self.bottom_button_property(button, "iconCustomEmojiId")?
            .as_string()
    }

    /// Returns the current text color of the button.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.bottom_button_text_color(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn bottom_button_text_color(&self, button: BottomButton) -> Option<String> {
        self.bottom_button_property(button, "textColor")?
            .as_string()
    }

    /// Returns the current background color of the button.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.bottom_button_color(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn bottom_button_color(&self, button: BottomButton) -> Option<String> {
        self.bottom_button_property(button, "color")?.as_string()
    }

    /// Returns whether the shine effect is enabled on the button.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.bottom_button_has_shine_effect(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn bottom_button_has_shine_effect(&self, button: BottomButton) -> bool {
        self.bottom_button_property(button, "hasShineEffect")
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// Returns the read-only type discriminator of the button.
    ///
    /// The value is `main` for [`BottomButton::Main`] and `secondary` for
    /// [`BottomButton::Secondary`]; `None` when the client does not report it.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.bottom_button_type(BottomButton::Main);
    /// }
    /// ```
    #[must_use]
    pub fn bottom_button_type(&self, button: BottomButton) -> Option<String> {
        self.bottom_button_property(button, "type")?.as_string()
    }

    /// Update bottom button state via `setParams`.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `params` cannot be serialised into a JS
    /// object, when the button object is missing from `Telegram.WebApp`, when
    /// `setParams` is absent or is not a function, or when the JS call throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, BottomButtonParams, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let params = BottomButtonParams {
    ///         text: Some("Send"),
    ///         ..Default::default()
    ///     };
    ///     let _ = app.set_bottom_button_params(BottomButton::Main, &params);
    /// }
    /// ```
    pub fn set_bottom_button_params(
        &self,
        button: BottomButton,
        params: &BottomButtonParams<'_>
    ) -> Result<(), JsValue> {
        let value = to_value(params).map_err(|err| JsValue::from_str(&err.to_string()))?;
        self.bottom_button_method(button, "setParams", Some(&value))
    }

    /// Update secondary button state via `setParams`, including position.
    ///
    /// # Errors
    /// Returns a `JsValue` error when `params` cannot be serialised into a JS
    /// object, when the button object is missing from `Telegram.WebApp`, when
    /// `setParams` is absent or is not a function, or when the JS call throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{
    ///     SecondaryButtonParams, SecondaryButtonPosition, TelegramWebApp
    /// };
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let params = SecondaryButtonParams {
    ///         position: Some(SecondaryButtonPosition::Left),
    ///         ..Default::default()
    ///     };
    ///     let _ = app.set_secondary_button_params(&params);
    /// }
    /// ```
    pub fn set_secondary_button_params(
        &self,
        params: &SecondaryButtonParams<'_>
    ) -> Result<(), JsValue> {
        let value = to_value(&params.common).map_err(|err| JsValue::from_str(&err.to_string()))?;
        if let Some(position) = params.position {
            let position =
                to_value(&position).map_err(|err| JsValue::from_str(&err.to_string()))?;
            Reflect::set(&value, &"position".into(), &position)?;
        }
        self.bottom_button_method(BottomButton::Secondary, "setParams", Some(&value))
    }

    /// Returns the configured position of the secondary button, if available.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{SecondaryButtonPosition, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.secondary_button_position();
    /// }
    /// ```
    #[must_use]
    pub fn secondary_button_position(&self) -> Option<SecondaryButtonPosition> {
        self.bottom_button_property(BottomButton::Secondary, "position")
            .and_then(|position| SecondaryButtonPosition::from_js_value(&position))
    }

    /// Set callback for `onClick()` on a bottom button.
    ///
    /// Returns an [`EventHandle`] that can be used to remove the callback.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn set_bottom_button_callback<F>(
        &self,
        button: BottomButton,
        callback: F
    ) -> Result<EventHandle<dyn FnMut()>, JsValue>
    where
        F: 'static + Fn()
    {
        let btn_val = Reflect::get(&self.inner, &button.js_name().into())?;
        let btn = btn_val.dyn_into::<Object>()?;
        let cb = Closure::<dyn FnMut()>::new(callback);
        let f = Reflect::get(&btn, &"onClick".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("onClick is not a function"))?;
        func.call1(&btn, cb.as_ref().unchecked_ref())?;
        Ok(EventHandle::new(btn, "offClick", None, cb))
    }

    /// Remove previously set bottom button callback.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn remove_bottom_button_callback(
        &self,
        handle: EventHandle<dyn FnMut()>
    ) -> Result<(), JsValue> {
        handle.unregister()
    }

    // === Back button operations ===

    /// Show back button.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn show_back_button(&self) -> Result<(), JsValue> {
        self.call_nested0("BackButton", "show")
    }

    /// Hide back button.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn hide_back_button(&self) -> Result<(), JsValue> {
        self.call_nested0("BackButton", "hide")
    }

    /// Registers a callback for the native back button.
    ///
    /// Returns an [`EventHandle`] that can be passed to
    /// [`remove_back_button_callback`](Self::remove_back_button_callback).
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// let handle = app.set_back_button_callback(|| {}).expect("callback");
    /// app.remove_back_button_callback(handle).unwrap();
    /// ```
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn set_back_button_callback<F>(
        &self,
        callback: F
    ) -> Result<EventHandle<dyn FnMut()>, JsValue>
    where
        F: 'static + Fn()
    {
        let back_button_val = Reflect::get(&self.inner, &"BackButton".into())?;
        let back_button = back_button_val.dyn_into::<Object>()?;
        let cb = Closure::<dyn FnMut()>::new(callback);
        let f = Reflect::get(&back_button, &"onClick".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("onClick is not a function"))?;
        func.call1(&back_button, cb.as_ref().unchecked_ref())?;
        Ok(EventHandle::new(back_button, "offClick", None, cb))
    }

    /// Remove previously set back button callback.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn remove_back_button_callback(
        &self,
        handle: EventHandle<dyn FnMut()>
    ) -> Result<(), JsValue> {
        handle.unregister()
    }

    /// Returns whether the native back button is visible.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// let _ = app.is_back_button_visible();
    /// ```
    #[must_use]
    pub fn is_back_button_visible(&self) -> bool {
        Reflect::get(&self.inner, &"BackButton".into())
            .ok()
            .and_then(|bb| Reflect::get(&bb, &"isVisible".into()).ok())
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    // === Settings button operations ===

    /// Show the native settings button.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn show_settings_button(&self) -> Result<(), JsValue> {
        self.call_nested0("SettingsButton", "show")
    }

    /// Hide the native settings button.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn hide_settings_button(&self) -> Result<(), JsValue> {
        self.call_nested0("SettingsButton", "hide")
    }

    /// Registers a callback for the native settings button.
    ///
    /// Returns an [`EventHandle`] that can be passed to
    /// [`remove_settings_button_callback`](Self::remove_settings_button_callback).
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn set_settings_button_callback<F>(
        &self,
        callback: F
    ) -> Result<EventHandle<dyn FnMut()>, JsValue>
    where
        F: 'static + Fn()
    {
        let button_val = Reflect::get(&self.inner, &"SettingsButton".into())?;
        let button = button_val.dyn_into::<Object>()?;
        let cb = Closure::<dyn FnMut()>::new(callback);
        let f = Reflect::get(&button, &"onClick".into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str("onClick is not a function"))?;
        func.call1(&button, cb.as_ref().unchecked_ref())?;
        Ok(EventHandle::new(button, "offClick", None, cb))
    }

    /// Remove previously set settings button callback.
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn remove_settings_button_callback(
        &self,
        handle: EventHandle<dyn FnMut()>
    ) -> Result<(), JsValue> {
        handle.unregister()
    }

    /// Returns whether the native settings button is visible.
    #[must_use]
    pub fn is_settings_button_visible(&self) -> bool {
        Reflect::get(&self.inner, &"SettingsButton".into())
            .ok()
            .and_then(|bb| Reflect::get(&bb, &"isVisible".into()).ok())
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    // === Legacy aliases for main button ===

    /// Legacy alias for [`Self::show_bottom_button`] with
    /// [`BottomButton::Main`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn show_main_button(&self) -> Result<(), JsValue> {
        self.show_bottom_button(BottomButton::Main)
    }

    /// Legacy alias for [`Self::hide_bottom_button`] with
    /// [`BottomButton::Main`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn hide_main_button(&self) -> Result<(), JsValue> {
        self.hide_bottom_button(BottomButton::Main)
    }

    /// Legacy alias for [`Self::set_bottom_button_text`] with
    /// [`BottomButton::Main`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn set_main_button_text(&self, text: &str) -> Result<(), JsValue> {
        self.set_bottom_button_text(BottomButton::Main, text)
    }

    /// Legacy alias for [`Self::set_bottom_button_color`] with
    /// [`BottomButton::Main`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn set_main_button_color(&self, color: &str) -> Result<(), JsValue> {
        self.set_bottom_button_color(BottomButton::Main, color)
    }

    /// Legacy alias for [`Self::set_bottom_button_text_color`] with
    /// [`BottomButton::Main`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn set_main_button_text_color(&self, color: &str) -> Result<(), JsValue> {
        self.set_bottom_button_text_color(BottomButton::Main, color)
    }

    /// Set custom emoji icon for the main button (Bot API 9.5+).
    ///
    /// Legacy alias for [`Self::set_bottom_button_icon_custom_emoji_id`] with
    /// [`BottomButton::Main`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.set_main_button_icon_custom_emoji_id("123456789");
    /// }
    /// ```
    pub fn set_main_button_icon_custom_emoji_id(&self, icon_id: &str) -> Result<(), JsValue> {
        self.set_bottom_button_icon_custom_emoji_id(BottomButton::Main, icon_id)
    }

    /// Enable the main bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.enable_main_button();
    /// }
    /// ```
    pub fn enable_main_button(&self) -> Result<(), JsValue> {
        self.enable_bottom_button(BottomButton::Main)
    }

    /// Disable the main bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.disable_main_button();
    /// }
    /// ```
    pub fn disable_main_button(&self) -> Result<(), JsValue> {
        self.disable_bottom_button(BottomButton::Main)
    }

    /// Show progress on the main bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.show_main_button_progress(false);
    /// }
    /// ```
    pub fn show_main_button_progress(&self, leave_active: bool) -> Result<(), JsValue> {
        self.show_bottom_button_progress(BottomButton::Main, leave_active)
    }

    /// Hide progress indicator from the main bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.hide_main_button_progress();
    /// }
    /// ```
    pub fn hide_main_button_progress(&self) -> Result<(), JsValue> {
        self.hide_bottom_button_progress(BottomButton::Main)
    }

    /// Update the main button state via
    /// [`set_bottom_button_params`](Self::set_bottom_button_params).
    ///
    /// # Errors
    /// Returns a `JsValue` error when `params` cannot be serialised into a JS
    /// object, when the button object is missing from `Telegram.WebApp`, when
    /// `setParams` is absent or is not a function, or when the JS call throws.
    pub fn set_main_button_params(&self, params: &BottomButtonParams<'_>) -> Result<(), JsValue> {
        self.set_bottom_button_params(BottomButton::Main, params)
    }

    /// Legacy alias for [`Self::set_bottom_button_callback`] with
    /// [`BottomButton::Main`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when its `onClick` property is not a function, or
    /// when the JavaScript call itself throws.
    pub fn set_main_button_callback<F>(
        &self,
        callback: F
    ) -> Result<EventHandle<dyn FnMut()>, JsValue>
    where
        F: 'static + Fn()
    {
        self.set_bottom_button_callback(BottomButton::Main, callback)
    }

    /// Remove callback for the main button.
    ///
    /// Legacy alias for [`Self::remove_bottom_button_callback`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the handle's `offClick` method is missing
    /// or is not a function, or when the JavaScript call itself throws.
    pub fn remove_main_button_callback(
        &self,
        handle: EventHandle<dyn FnMut()>
    ) -> Result<(), JsValue> {
        self.remove_bottom_button_callback(handle)
    }

    // === Secondary button convenience methods ===

    /// Show the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn show_secondary_button(&self) -> Result<(), JsValue> {
        self.show_bottom_button(BottomButton::Secondary)
    }

    /// Hide the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn hide_secondary_button(&self) -> Result<(), JsValue> {
        self.hide_bottom_button(BottomButton::Secondary)
    }

    /// Set text for the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn set_secondary_button_text(&self, text: &str) -> Result<(), JsValue> {
        self.set_bottom_button_text(BottomButton::Secondary, text)
    }

    /// Set color for the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn set_secondary_button_color(&self, color: &str) -> Result<(), JsValue> {
        self.set_bottom_button_color(BottomButton::Secondary, color)
    }

    /// Set text color for the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    pub fn set_secondary_button_text_color(&self, color: &str) -> Result<(), JsValue> {
        self.set_bottom_button_text_color(BottomButton::Secondary, color)
    }

    /// Set custom emoji icon for the secondary button (Bot API 9.5+).
    ///
    /// Convenience alias for [`Self::set_bottom_button_icon_custom_emoji_id`]
    /// with [`BottomButton::Secondary`].
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.set_secondary_button_icon_custom_emoji_id("123456789");
    /// }
    /// ```
    pub fn set_secondary_button_icon_custom_emoji_id(&self, icon_id: &str) -> Result<(), JsValue> {
        self.set_bottom_button_icon_custom_emoji_id(BottomButton::Secondary, icon_id)
    }

    /// Enable the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.enable_secondary_button();
    /// }
    /// ```
    pub fn enable_secondary_button(&self) -> Result<(), JsValue> {
        self.enable_bottom_button(BottomButton::Secondary)
    }

    /// Disable the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.disable_secondary_button();
    /// }
    /// ```
    pub fn disable_secondary_button(&self) -> Result<(), JsValue> {
        self.disable_bottom_button(BottomButton::Secondary)
    }

    /// Show progress on the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.show_secondary_button_progress(false);
    /// }
    /// ```
    pub fn show_secondary_button_progress(&self, leave_active: bool) -> Result<(), JsValue> {
        self.show_bottom_button_progress(BottomButton::Secondary, leave_active)
    }

    /// Hide progress indicator from the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when the underlying method is absent or is not a
    /// function, or when the JavaScript call itself throws.
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::TelegramWebApp;
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let _ = app.hide_secondary_button_progress();
    /// }
    /// ```
    pub fn hide_secondary_button_progress(&self) -> Result<(), JsValue> {
        self.hide_bottom_button_progress(BottomButton::Secondary)
    }

    /// Set callback for the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the button object is missing from
    /// `Telegram.WebApp`, when its `onClick` property is not a function, or
    /// when the JavaScript call itself throws.
    pub fn set_secondary_button_callback<F>(
        &self,
        callback: F
    ) -> Result<EventHandle<dyn FnMut()>, JsValue>
    where
        F: 'static + Fn()
    {
        self.set_bottom_button_callback(BottomButton::Secondary, callback)
    }

    /// Remove callback for the secondary bottom button.
    ///
    /// # Errors
    /// Returns a `JsValue` error when the handle's `offClick` method is missing
    /// or is not a function, or when the JavaScript call itself throws.
    pub fn remove_secondary_button_callback(
        &self,
        handle: EventHandle<dyn FnMut()>
    ) -> Result<(), JsValue> {
        self.remove_bottom_button_callback(handle)
    }

    /// Hide the on-screen keyboard.
    /// Call `WebApp.hideKeyboard()`.
    ///
    /// # Examples
    /// ```no_run
    /// # use telegram_webapp_sdk::webapp::TelegramWebApp;
    /// # let app = TelegramWebApp::instance().unwrap();
    /// app.hide_keyboard().unwrap();
    /// ```
    ///
    /// # Errors
    /// Returns [`JsValue`] if the underlying JS call fails.
    pub fn hide_keyboard(&self) -> Result<(), JsValue> {
        self.call0("hideKeyboard")
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use js_sys::{Array, Function, Object, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use crate::webapp::{
        TelegramWebApp,
        types::{
            BottomButton, BottomButtonParams, SecondaryButtonParams, SecondaryButtonPosition
        }
    };

    wasm_bindgen_test_configure!(run_in_browser);

    const BUTTON_METHODS: [&str; 9] = [
        "show",
        "hide",
        "setText",
        "setIconCustomEmojiId",
        "enable",
        "disable",
        "showProgress",
        "hideProgress",
        "setParams"
    ];

    /// Builds a fresh `window.Telegram.WebApp` and returns it.
    fn install_webapp() -> Object {
        let win = window().expect("window");
        let telegram = Object::new();
        let webapp = Object::new();
        Reflect::set(&win, &"Telegram".into(), &telegram).expect("set Telegram");
        Reflect::set(&telegram, &"WebApp".into(), &webapp).expect("set WebApp");
        webapp
    }

    /// Installs an object under `name` on `webapp` whose listed methods record
    /// every call into a `calls` array, plus `onClick`/`offClick` hooks.
    fn install_fake(webapp: &Object, name: &str, methods: &[&str]) -> Object {
        let fake = Object::new();
        Reflect::set(&fake, &"calls".into(), &Array::new().into()).expect("create call log");
        let suffix = "args.length ? '=' + JSON.stringify(args[0]) : ''";
        for &method in methods {
            let body = format!("this.calls.push('{method}' + ({suffix}));");
            let recorder = Function::new_with_args("...args", &body);
            Reflect::set(&fake, &method.into(), &recorder.into()).expect("install method");
        }
        for (method, extra) in [("onClick", "this.handler = cb;"), ("offClick", "")] {
            let body = format!("this.calls.push('{method}'); {extra}");
            let hook = Function::new_with_args("cb", &body);
            Reflect::set(&fake, &method.into(), &hook.into()).expect("install click hook");
        }
        Reflect::set(webapp, &name.into(), &JsValue::from(fake.clone()))
            .expect("install nested object");
        fake
    }

    /// Assigns `value` to `property` on `target`.
    fn add_property(target: &Object, property: &str, value: &JsValue) {
        Reflect::set(target, &property.into(), value).expect("set property");
    }

    /// Makes reading `property` on `target` throw instead of returning a value.
    fn add_throwing_getter(target: &Object, property: &str) {
        let descriptor = Object::new();
        let getter = Function::new_with_args("", "throw 'bridge refused the lookup';");
        Reflect::set(&descriptor, &"get".into(), &getter.into()).expect("set getter");
        Reflect::set(&descriptor, &"configurable".into(), &true.into()).expect("set configurable");
        Reflect::define_property(target, &property.into(), &descriptor)
            .expect("define throwing getter");
    }

    /// Replaces `method` on `target` with a function that throws.
    fn add_throwing_method(target: &Object, method: &str, message: &str) {
        let body = format!("throw '{message}';");
        let thrower = Function::new_with_args("", &body);
        Reflect::set(target, &method.into(), &thrower.into()).expect("install thrower");
    }

    /// Reads back the calls recorded by `install_fake`.
    fn calls_of(target: &Object) -> Vec<String> {
        let log = Reflect::get(target, &"calls".into()).expect("call log");
        let entries = log.dyn_into::<Array>().expect("call log array");
        (0..entries.length())
            .map(|index| entries.get(index).as_string().expect("recorded call"))
            .collect()
    }

    /// Invokes the callback the fake stored from its `onClick` hook.
    fn fire_handler(target: &Object) {
        let handler = Reflect::get(target, &"handler".into()).expect("handler");
        let function = handler.dyn_ref::<Function>().expect("handler function");
        function.call0(&JsValue::NULL).expect("invoke handler");
    }

    #[wasm_bindgen_test]
    fn bottom_button_setters_reach_the_named_button_object() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        install_fake(&webapp, "SecondaryButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");

        app.show_bottom_button(BottomButton::Main).expect("show");
        app.hide_bottom_button(BottomButton::Main).expect("hide");
        app.set_bottom_button_text(BottomButton::Main, "Send")
            .expect("setText");
        app.set_bottom_button_icon_custom_emoji_id(BottomButton::Main, "123456789")
            .expect("icon");
        app.enable_bottom_button(BottomButton::Main)
            .expect("enable");
        app.disable_bottom_button(BottomButton::Main)
            .expect("disable");
        app.show_bottom_button_progress(BottomButton::Main, true)
            .expect("showProgress");
        app.hide_bottom_button_progress(BottomButton::Main)
            .expect("hideProgress");

        assert_eq!(
            calls_of(&main).as_slice(),
            [
                "show",
                "hide",
                "setText=\"Send\"",
                "setIconCustomEmojiId=\"123456789\"",
                "enable",
                "disable",
                "showProgress=true",
                "hideProgress"
            ]
        );
    }

    #[wasm_bindgen_test]
    fn color_setters_route_through_set_params() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");

        app.set_bottom_button_color(BottomButton::Main, "#ff0000")
            .expect("color");
        app.set_bottom_button_text_color(BottomButton::Main, "#ffffff")
            .expect("text color");

        assert_eq!(
            calls_of(&main).as_slice(),
            [
                "setParams={\"color\":\"#ff0000\"}",
                "setParams={\"text_color\":\"#ffffff\"}"
            ]
        );
    }

    #[wasm_bindgen_test]
    fn set_bottom_button_params_serialises_every_field() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");
        let params = BottomButtonParams {
            text:                 Some("Pay"),
            color:                Some("#112233"),
            text_color:           Some("#ffffff"),
            is_active:            Some(true),
            is_visible:           Some(false),
            has_shine_effect:     Some(true),
            icon_custom_emoji_id: Some("42")
        };

        app.set_bottom_button_params(BottomButton::Main, &params)
            .expect("params");

        let expected = concat!(
            "setParams={\"text\":\"Pay\",\"color\":\"#112233\",",
            "\"text_color\":\"#ffffff\",\"is_active\":true,",
            "\"is_visible\":false,\"has_shine_effect\":true,",
            "\"icon_custom_emoji_id\":\"42\"}"
        );
        assert_eq!(calls_of(&main).as_slice(), [expected]);
    }

    #[wasm_bindgen_test]
    fn bottom_button_getters_read_the_button_state() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_property(&main, "isVisible", &JsValue::from(true));
        add_property(&main, "isActive", &JsValue::from(false));
        add_property(&main, "isProgressVisible", &JsValue::from(true));
        add_property(&main, "hasShineEffect", &JsValue::from(true));
        add_property(&main, "text", &JsValue::from("Send"));
        add_property(&main, "textColor", &JsValue::from("#ffffff"));
        add_property(&main, "color", &JsValue::from("#ff0000"));
        add_property(&main, "iconCustomEmojiId", &JsValue::from("123456789"));
        add_property(&main, "type", &JsValue::from("main"));
        let app = TelegramWebApp::instance().expect("instance");

        assert!(app.is_bottom_button_visible(BottomButton::Main));
        assert!(!app.is_bottom_button_active(BottomButton::Main));
        assert!(app.is_bottom_button_progress_visible(BottomButton::Main));
        assert!(app.bottom_button_has_shine_effect(BottomButton::Main));
        assert_eq!(
            app.bottom_button_text(BottomButton::Main).as_deref(),
            Some("Send")
        );
        assert_eq!(
            app.bottom_button_text_color(BottomButton::Main).as_deref(),
            Some("#ffffff")
        );
        assert_eq!(
            app.bottom_button_color(BottomButton::Main).as_deref(),
            Some("#ff0000")
        );
        assert_eq!(
            app.bottom_button_icon_custom_emoji_id(BottomButton::Main)
                .as_deref(),
            Some("123456789")
        );
        assert_eq!(
            app.bottom_button_type(BottomButton::Main).as_deref(),
            Some("main")
        );
    }

    #[wasm_bindgen_test]
    fn bottom_button_getters_default_when_state_is_missing() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        assert!(!app.is_bottom_button_visible(BottomButton::Main));
        assert!(!app.is_bottom_button_active(BottomButton::Secondary));
        assert!(!app.is_bottom_button_progress_visible(BottomButton::Main));
        assert!(!app.bottom_button_has_shine_effect(BottomButton::Secondary));
        assert!(app.bottom_button_text(BottomButton::Main).is_none());
        assert!(app.bottom_button_color(BottomButton::Main).is_none());
        assert!(
            app.bottom_button_text_color(BottomButton::Secondary)
                .is_none()
        );
        assert!(
            app.bottom_button_icon_custom_emoji_id(BottomButton::Main)
                .is_none()
        );
        assert!(app.bottom_button_type(BottomButton::Main).is_none());
        assert!(app.secondary_button_position().is_none());
    }

    #[wasm_bindgen_test]
    fn bottom_button_getters_default_on_a_wrong_typed_value() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_property(&main, "isVisible", &JsValue::from(1));
        add_property(&main, "isActive", &JsValue::from("yes"));
        add_property(&main, "isProgressVisible", &JsValue::NULL);
        add_property(&main, "hasShineEffect", &JsValue::from(0));
        add_property(&main, "text", &JsValue::from(7));
        add_property(&main, "color", &JsValue::from(true));
        let app = TelegramWebApp::instance().expect("instance");

        assert!(!app.is_bottom_button_visible(BottomButton::Main));
        assert!(!app.is_bottom_button_active(BottomButton::Main));
        assert!(!app.is_bottom_button_progress_visible(BottomButton::Main));
        assert!(!app.bottom_button_has_shine_effect(BottomButton::Main));
        assert!(app.bottom_button_text(BottomButton::Main).is_none());
        assert!(app.bottom_button_color(BottomButton::Main).is_none());
    }

    #[wasm_bindgen_test]
    fn secondary_button_convenience_methods_reach_secondary_button() {
        let webapp = install_webapp();
        let secondary = install_fake(&webapp, "SecondaryButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");

        app.show_secondary_button().expect("show");
        app.hide_secondary_button().expect("hide");
        app.set_secondary_button_text("Cancel").expect("text");
        app.set_secondary_button_color("#eeeeee").expect("color");
        app.set_secondary_button_text_color("#111111")
            .expect("text color");
        app.set_secondary_button_icon_custom_emoji_id("555")
            .expect("icon");
        app.enable_secondary_button().expect("enable");
        app.disable_secondary_button().expect("disable");
        app.show_secondary_button_progress(true).expect("progress");
        app.hide_secondary_button_progress().expect("hide progress");

        assert_eq!(
            calls_of(&secondary).as_slice(),
            [
                "show",
                "hide",
                "setText=\"Cancel\"",
                "setParams={\"color\":\"#eeeeee\"}",
                "setParams={\"text_color\":\"#111111\"}",
                "setIconCustomEmojiId=\"555\"",
                "enable",
                "disable",
                "showProgress=true",
                "hideProgress"
            ]
        );
    }

    #[wasm_bindgen_test]
    fn main_button_aliases_reach_main_button() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");
        let params = BottomButtonParams {
            text: Some("OK"),
            is_active: Some(false),
            ..Default::default()
        };

        app.show_main_button().expect("show");
        app.hide_main_button().expect("hide");
        app.set_main_button_text("OK").expect("text");
        app.set_main_button_color("#00ff00").expect("color");
        app.set_main_button_text_color("#000000")
            .expect("text color");
        app.set_main_button_icon_custom_emoji_id("999")
            .expect("icon");
        app.enable_main_button().expect("enable");
        app.disable_main_button().expect("disable");
        app.show_main_button_progress(false).expect("progress");
        app.hide_main_button_progress().expect("hide progress");
        app.set_main_button_params(&params).expect("params");

        assert_eq!(
            calls_of(&main).as_slice(),
            [
                "show",
                "hide",
                "setText=\"OK\"",
                "setParams={\"color\":\"#00ff00\"}",
                "setParams={\"text_color\":\"#000000\"}",
                "setIconCustomEmojiId=\"999\"",
                "enable",
                "disable",
                "showProgress=false",
                "hideProgress",
                "setParams={\"text\":\"OK\",\"is_active\":false}"
            ]
        );
    }

    #[wasm_bindgen_test]
    fn set_secondary_button_params_serialises_common_and_position() {
        let webapp = install_webapp();
        let secondary = install_fake(&webapp, "SecondaryButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");
        let params = SecondaryButtonParams {
            common:   BottomButtonParams {
                text: Some("Cancel"),
                ..Default::default()
            },
            position: Some(SecondaryButtonPosition::Left)
        };

        app.set_secondary_button_params(&params).expect("params");

        assert_eq!(
            calls_of(&secondary).as_slice(),
            ["setParams={\"text\":\"Cancel\",\"position\":\"left\"}"]
        );
    }

    #[wasm_bindgen_test]
    fn set_secondary_button_params_omits_a_missing_position() {
        let webapp = install_webapp();
        let secondary = install_fake(&webapp, "SecondaryButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");
        let params = SecondaryButtonParams {
            common:   BottomButtonParams {
                is_visible: Some(true),
                ..Default::default()
            },
            position: None
        };

        app.set_secondary_button_params(&params).expect("params");

        assert_eq!(
            calls_of(&secondary).as_slice(),
            ["setParams={\"is_visible\":true}"]
        );
    }

    #[wasm_bindgen_test]
    fn secondary_button_position_maps_known_and_unknown_values() {
        let webapp = install_webapp();
        let secondary = install_fake(&webapp, "SecondaryButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");

        add_property(&secondary, "position", &JsValue::from("right"));
        assert_eq!(
            app.secondary_button_position(),
            Some(SecondaryButtonPosition::Right)
        );
        add_property(&secondary, "position", &JsValue::from("top"));
        assert_eq!(
            app.secondary_button_position(),
            Some(SecondaryButtonPosition::Top)
        );
        add_property(&secondary, "position", &JsValue::from("bottom"));
        assert_eq!(
            app.secondary_button_position(),
            Some(SecondaryButtonPosition::Bottom)
        );
        add_property(&secondary, "position", &JsValue::from("diagonal"));
        assert!(app.secondary_button_position().is_none());
        add_property(&secondary, "position", &JsValue::from(3));
        assert!(app.secondary_button_position().is_none());
    }

    #[wasm_bindgen_test]
    fn hide_keyboard_calls_the_webapp_method() {
        let webapp = install_webapp();
        let hide = Function::new_with_args("", "this.keyboardHidden = true;");
        Reflect::set(&webapp, &"hideKeyboard".into(), &hide.into()).expect("install method");
        let app = TelegramWebApp::instance().expect("instance");

        app.hide_keyboard().expect("hideKeyboard");

        let flag = Reflect::get(&webapp, &"keyboardHidden".into()).expect("flag");
        assert_eq!(flag.as_bool(), Some(true));
    }

    #[wasm_bindgen_test]
    fn hide_keyboard_reports_a_missing_method() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.hide_keyboard().expect_err("no hideKeyboard");
        assert_eq!(err.as_string().as_deref(), Some("not a function"));
    }

    #[wasm_bindgen_test]
    fn bottom_button_call_reports_a_failed_object_lookup() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_throwing_getter(&webapp, "SecondaryButton");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_bottom_button(BottomButton::Secondary)
            .expect_err("getter throws");
        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );

        app.show_bottom_button(BottomButton::Main)
            .expect("main untouched");
        assert_eq!(calls_of(&main).as_slice(), ["show"]);
    }

    #[wasm_bindgen_test]
    fn bottom_button_call_reports_a_button_that_is_not_an_object() {
        let webapp = install_webapp();
        add_property(&webapp, "MainButton", &JsValue::from("unavailable"));
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_bottom_button(BottomButton::Main)
            .expect_err("not an object");
        assert_eq!(err.as_string().as_deref(), Some("unavailable"));
    }

    #[wasm_bindgen_test]
    fn bottom_button_call_reports_a_method_that_is_not_callable() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &[]);
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .show_bottom_button(BottomButton::Main)
            .expect_err("no show method");
        assert_eq!(err.as_string().as_deref(), Some("not a function"));

        add_property(&main, "show", &JsValue::from(42));
        let err = app
            .show_bottom_button(BottomButton::Main)
            .expect_err("not a function");
        assert_eq!(err.as_string().as_deref(), Some("not a function"));
    }

    #[wasm_bindgen_test]
    fn bottom_button_call_reports_a_method_that_throws() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_throwing_method(&main, "hide", "hide exploded");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .hide_bottom_button(BottomButton::Main)
            .expect_err("throws");
        assert_eq!(err.as_string().as_deref(), Some("hide exploded"));
    }

    #[wasm_bindgen_test]
    fn bottom_button_call_reports_a_failing_method_lookup() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_throwing_getter(&main, "setText");
        let app = TelegramWebApp::instance().expect("instance");

        let err = app
            .set_bottom_button_text(BottomButton::Main, "Send")
            .expect_err("getter throws");
        assert_eq!(
            err.as_string().as_deref(),
            Some("bridge refused the lookup")
        );
    }

    #[wasm_bindgen_test]
    fn bottom_button_callback_is_registered_fired_and_removed() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let handle = app
            .set_bottom_button_callback(BottomButton::Main, move || {
                tracker.set(tracker.get() + 1);
            })
            .expect("register");
        assert_eq!(calls_of(&main).as_slice(), ["onClick"]);

        fire_handler(&main);
        fire_handler(&main);
        assert_eq!(hits.get(), 2);

        app.remove_bottom_button_callback(handle).expect("remove");
        assert_eq!(calls_of(&main).as_slice(), ["onClick", "offClick"]);
    }

    #[wasm_bindgen_test]
    fn main_button_callback_alias_registers_and_removes() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let handle = app
            .set_main_button_callback(move || tracker.set(tracker.get() + 1))
            .expect("register");
        fire_handler(&main);
        assert_eq!(hits.get(), 1);

        app.remove_main_button_callback(handle).expect("remove");
        assert_eq!(calls_of(&main).as_slice(), ["onClick", "offClick"]);
    }

    #[wasm_bindgen_test]
    fn secondary_button_callback_alias_registers_and_removes() {
        let webapp = install_webapp();
        let secondary = install_fake(&webapp, "SecondaryButton", &BUTTON_METHODS);
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let handle = app
            .set_secondary_button_callback(move || tracker.set(tracker.get() + 1))
            .expect("register");
        fire_handler(&secondary);
        assert_eq!(hits.get(), 1);

        app.remove_secondary_button_callback(handle)
            .expect("remove");
        assert_eq!(calls_of(&secondary).as_slice(), ["onClick", "offClick"]);
    }

    #[wasm_bindgen_test]
    fn bottom_button_callback_reports_a_handler_that_is_not_a_function() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_property(&main, "onClick", &JsValue::from(7));
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let err = app
            .set_bottom_button_callback(BottomButton::Main, move || {
                tracker.set(tracker.get() + 1);
            })
            .err()
            .expect("registration must fail");

        assert_eq!(
            err.as_string().as_deref(),
            Some("onClick is not a function")
        );
        assert_eq!(hits.get(), 0);
    }

    #[wasm_bindgen_test]
    fn bottom_button_callback_reports_a_throwing_registration() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_throwing_method(&main, "onClick", "click exploded");
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let err = app
            .set_bottom_button_callback(BottomButton::Main, move || {
                tracker.set(tracker.get() + 1);
            })
            .err()
            .expect("registration must fail");

        assert_eq!(err.as_string().as_deref(), Some("click exploded"));
        assert_eq!(hits.get(), 0);
    }

    #[wasm_bindgen_test]
    fn bottom_button_callback_reports_a_button_that_is_not_an_object() {
        let webapp = install_webapp();
        add_property(&webapp, "SecondaryButton", &JsValue::from("unavailable"));
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let err = app
            .set_bottom_button_callback(BottomButton::Secondary, move || {
                tracker.set(tracker.get() + 1);
            })
            .err()
            .expect("registration must fail");

        assert_eq!(err.as_string().as_deref(), Some("unavailable"));
        assert_eq!(hits.get(), 0);
    }

    #[wasm_bindgen_test]
    fn bottom_button_callback_reports_a_missing_button_object() {
        let _webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let err = app
            .set_bottom_button_callback(BottomButton::Secondary, move || {
                tracker.set(tracker.get() + 1);
            })
            .err()
            .expect("registration must fail");

        assert!(err.is_undefined());
        assert_eq!(hits.get(), 0);
    }

    #[wasm_bindgen_test]
    fn bottom_button_callback_removal_reports_a_missing_off_click_hook() {
        let webapp = install_webapp();
        let main = install_fake(&webapp, "MainButton", &BUTTON_METHODS);
        add_property(&main, "offClick", &JsValue::from(0));
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let handle = app
            .set_bottom_button_callback(BottomButton::Main, move || {
                tracker.set(tracker.get() + 1);
            })
            .expect("register");

        let err = app
            .remove_bottom_button_callback(handle)
            .expect_err("offClick broken");
        assert_eq!(
            err.as_string().as_deref(),
            Some("offClick is not a function")
        );
        assert_eq!(hits.get(), 0);
    }

    #[wasm_bindgen_test]
    fn back_button_show_and_hide_reach_the_back_button_object() {
        let webapp = install_webapp();
        let back = install_fake(&webapp, "BackButton", &["show", "hide"]);
        let app = TelegramWebApp::instance().expect("instance");

        app.show_back_button().expect("show");
        app.hide_back_button().expect("hide");

        assert_eq!(calls_of(&back).as_slice(), ["show", "hide"]);
    }

    #[wasm_bindgen_test]
    fn back_button_call_reports_a_button_without_the_method() {
        let webapp = install_webapp();
        let bare = Object::new();
        add_property(&webapp, "BackButton", &bare.into());
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.show_back_button().expect_err("no show method");
        assert_eq!(err.as_string().as_deref(), Some("not a function"));
    }

    #[wasm_bindgen_test]
    fn back_button_callback_is_registered_fired_and_removed() {
        let webapp = install_webapp();
        let back = install_fake(&webapp, "BackButton", &["show", "hide"]);
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let handle = app
            .set_back_button_callback(move || tracker.set(tracker.get() + 1))
            .expect("register");
        fire_handler(&back);
        assert_eq!(hits.get(), 1);

        app.remove_back_button_callback(handle).expect("remove");
        assert_eq!(calls_of(&back).as_slice(), ["onClick", "offClick"]);
    }

    #[wasm_bindgen_test]
    fn back_button_callback_reports_a_handler_that_is_not_a_function() {
        let webapp = install_webapp();
        let back = install_fake(&webapp, "BackButton", &["show", "hide"]);
        add_property(&back, "onClick", &JsValue::from(7));
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let err = app
            .set_back_button_callback(move || tracker.set(tracker.get() + 1))
            .err()
            .expect("registration must fail");

        assert_eq!(
            err.as_string().as_deref(),
            Some("onClick is not a function")
        );
        assert_eq!(hits.get(), 0);
    }

    #[wasm_bindgen_test]
    fn back_button_visibility_reads_the_nested_flag() {
        let webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");
        assert!(!app.is_back_button_visible());

        let back = install_fake(&webapp, "BackButton", &["show", "hide"]);
        assert!(!app.is_back_button_visible());
        add_property(&back, "isVisible", &JsValue::from(true));
        assert!(app.is_back_button_visible());
        add_property(&back, "isVisible", &JsValue::from("yes"));
        assert!(!app.is_back_button_visible());
    }

    #[wasm_bindgen_test]
    fn settings_button_show_and_hide_reach_the_settings_button_object() {
        let webapp = install_webapp();
        let settings = install_fake(&webapp, "SettingsButton", &["show", "hide"]);
        let app = TelegramWebApp::instance().expect("instance");

        app.show_settings_button().expect("show");
        app.hide_settings_button().expect("hide");

        assert_eq!(calls_of(&settings).as_slice(), ["show", "hide"]);
    }

    #[wasm_bindgen_test]
    fn settings_button_call_reports_a_button_without_the_method() {
        let webapp = install_webapp();
        let bare = Object::new();
        add_property(&webapp, "SettingsButton", &bare.into());
        let app = TelegramWebApp::instance().expect("instance");

        let err = app.show_settings_button().expect_err("no show method");
        assert_eq!(err.as_string().as_deref(), Some("not a function"));
    }

    #[wasm_bindgen_test]
    fn settings_button_callback_is_registered_fired_and_removed() {
        let webapp = install_webapp();
        let settings = install_fake(&webapp, "SettingsButton", &["show", "hide"]);
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let handle = app
            .set_settings_button_callback(move || tracker.set(tracker.get() + 1))
            .expect("register");
        fire_handler(&settings);
        assert_eq!(hits.get(), 1);

        app.remove_settings_button_callback(handle).expect("remove");
        assert_eq!(calls_of(&settings).as_slice(), ["onClick", "offClick"]);
    }

    #[wasm_bindgen_test]
    fn settings_button_callback_reports_a_handler_that_is_not_a_function() {
        let webapp = install_webapp();
        let settings = install_fake(&webapp, "SettingsButton", &["show", "hide"]);
        add_property(&settings, "onClick", &JsValue::from(7));
        let app = TelegramWebApp::instance().expect("instance");
        let hits = Rc::new(Cell::new(0usize));
        let tracker = Rc::clone(&hits);

        let err = app
            .set_settings_button_callback(move || tracker.set(tracker.get() + 1))
            .err()
            .expect("registration must fail");

        assert_eq!(
            err.as_string().as_deref(),
            Some("onClick is not a function")
        );
        assert_eq!(hits.get(), 0);
    }

    #[wasm_bindgen_test]
    fn settings_button_visibility_reads_the_nested_flag() {
        let webapp = install_webapp();
        let app = TelegramWebApp::instance().expect("instance");
        assert!(!app.is_settings_button_visible());

        let settings = install_fake(&webapp, "SettingsButton", &["show", "hide"]);
        assert!(!app.is_settings_button_visible());
        add_property(&settings, "isVisible", &JsValue::from(true));
        assert!(app.is_settings_button_visible());
        add_property(&settings, "isVisible", &JsValue::from(0));
        assert!(!app.is_settings_button_visible());
    }
}
