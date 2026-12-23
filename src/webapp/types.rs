// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use js_sys::{Function, Object, Reflect};
use serde::Serialize;
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};

use crate::logger;

/// Handle returned when registering callbacks.
///
/// Automatically unregisters the callback when dropped, implementing RAII
/// cleanup pattern to prevent memory leaks.
///
/// # Examples
///
/// ```no_run
/// use telegram_webapp_sdk::TelegramWebApp;
///
/// if let Some(app) = TelegramWebApp::instance() {
///     // Handle is automatically cleaned up when scope ends
///     let handle = app
///         .on_theme_changed(|| {
///             println!("Theme changed!");
///         })
///         .expect("subscribe");
///
///     // No manual cleanup needed - Drop handles it
/// } // <- handle dropped here, callback unregistered automatically
/// ```
pub struct EventHandle<T: ?Sized> {
    pub(super) target:       Object,
    pub(super) method:       &'static str,
    pub(super) event:        Option<String>,
    pub(super) callback:     Closure<T>,
    pub(super) unregistered: bool
}

impl<T: ?Sized> EventHandle<T> {
    pub(super) const fn new(
        target: Object,
        method: &'static str,
        event: Option<String>,
        callback: Closure<T>
    ) -> Self {
        Self {
            target,
            method,
            event,
            callback,
            unregistered: false
        }
    }

    pub(crate) fn unregister(mut self) -> Result<(), JsValue> {
        if self.unregistered {
            return Ok(());
        }

        let f = Reflect::get(&self.target, &self.method.into())?;
        let func = f
            .dyn_ref::<Function>()
            .ok_or_else(|| JsValue::from_str(&format!("{} is not a function", self.method)))?;
        match &self.event {
            Some(event) => func.call2(
                &self.target,
                &event.clone().into(),
                self.callback.as_ref().unchecked_ref()
            )?,
            None => func.call1(&self.target, self.callback.as_ref().unchecked_ref())?
        };

        self.unregistered = true;
        Ok(())
    }
}

impl<T: ?Sized> Drop for EventHandle<T> {
    /// Automatically unregisters the event callback when the handle is dropped.
    ///
    /// This implements the RAII pattern, ensuring that event handlers are
    /// properly cleaned up even if the user forgets to manually unregister.
    /// Errors during unregistration are logged but do not panic.
    fn drop(&mut self) {
        if self.unregistered {
            return;
        }

        let Ok(f) = Reflect::get(&self.target, &self.method.into()) else {
            logger::error("Failed to get unregister method");
            return;
        };

        let Some(func) = f.dyn_ref::<Function>() else {
            logger::error(&format!("{} is not a function", self.method));
            return;
        };

        let result = match &self.event {
            Some(event) => func.call2(
                &self.target,
                &event.clone().into(),
                self.callback.as_ref().unchecked_ref()
            ),
            None => func.call1(&self.target, self.callback.as_ref().unchecked_ref())
        };

        if result.is_err() {
            logger::error("Failed to unregister event callback");
        }

        self.unregistered = true;
    }
}

/// Identifies which bottom button to operate on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BottomButton {
    /// Primary bottom button.
    Main,
    /// Secondary bottom button.
    Secondary
}

impl BottomButton {
    pub(super) const fn js_name(self) -> &'static str {
        match self {
            Self::Main => "MainButton",
            Self::Secondary => "SecondaryButton"
        }
    }
}

/// Position of the secondary bottom button.
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::webapp::{SecondaryButtonPosition, TelegramWebApp};
///
/// if let Some(app) = TelegramWebApp::instance() {
///     match app.secondary_button_position() {
///         Some(SecondaryButtonPosition::Top) => {}
///         _ => {}
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SecondaryButtonPosition {
    /// Displayed above the main button.
    Top,
    /// Displayed to the left of the main button.
    Left,
    /// Displayed below the main button.
    Bottom,
    /// Displayed to the right of the main button.
    Right
}

impl SecondaryButtonPosition {
    pub(super) fn from_js_value(value: &JsValue) -> Option<Self> {
        let as_str = value.as_string()?;
        match as_str.as_str() {
            "top" => Some(Self::Top),
            "left" => Some(Self::Left),
            "bottom" => Some(Self::Bottom),
            "right" => Some(Self::Right),
            _ => None
        }
    }
}

/// Safe area insets reported by Telegram.
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::webapp::{SafeAreaInset, TelegramWebApp};
///
/// if let Some(app) = TelegramWebApp::instance() {
///     if let Some(SafeAreaInset {
///         top,
///         bottom,
///         ..
///     }) = app.safe_area_inset()
///     {
///         let _ = (top, bottom);
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SafeAreaInset {
    /// Distance from the top edge in CSS pixels.
    pub top:    f64,
    /// Distance from the bottom edge in CSS pixels.
    pub bottom: f64,
    /// Distance from the left edge in CSS pixels.
    pub left:   f64,
    /// Distance from the right edge in CSS pixels.
    pub right:  f64
}

impl SafeAreaInset {
    pub(super) fn from_js(value: JsValue) -> Option<Self> {
        let object = value.dyn_into::<Object>().ok()?;
        let top = Reflect::get(&object, &"top".into()).ok()?.as_f64()?;
        let bottom = Reflect::get(&object, &"bottom".into()).ok()?.as_f64()?;
        let left = Reflect::get(&object, &"left".into()).ok()?.as_f64()?;
        let right = Reflect::get(&object, &"right".into()).ok()?.as_f64()?;
        Some(Self {
            top,
            bottom,
            left,
            right
        })
    }
}

/// Parameters accepted by bottom buttons when updating state via `setParams`.
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::webapp::{BottomButton, BottomButtonParams, TelegramWebApp};
///
/// if let Some(app) = TelegramWebApp::instance() {
///     let params = BottomButtonParams {
///         text: Some("Send"),
///         is_active: Some(true),
///         ..Default::default()
///     };
///     let _ = app.set_bottom_button_params(BottomButton::Main, &params);
/// }
/// ```
#[derive(Debug, Default, Serialize)]
pub struct BottomButtonParams<'a> {
    /// Text label displayed on the button.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text:                 Option<&'a str>,
    /// Button background color as a `#RRGGBB` hex string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub color:                Option<&'a str>,
    /// Button text color as a `#RRGGBB` hex string.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text_color:           Option<&'a str>,
    /// Whether the button is active (tappable) rather than disabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active:            Option<bool>,
    /// Whether the button is visible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_visible:           Option<bool>,
    /// Whether the button plays a shimmering shine animation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_shine_effect:     Option<bool>,
    /// Custom emoji ID for the button icon (Bot API 9.5+).
    ///
    /// # Examples
    /// ```no_run
    /// use telegram_webapp_sdk::webapp::{BottomButton, BottomButtonParams, TelegramWebApp};
    ///
    /// if let Some(app) = TelegramWebApp::instance() {
    ///     let params = BottomButtonParams {
    ///         text: Some("Send"),
    ///         icon_custom_emoji_id: Some("123456789"),
    ///         ..Default::default()
    ///     };
    ///     let _ = app.set_bottom_button_params(BottomButton::Main, &params);
    /// }
    /// ```
    #[serde(
        skip_serializing_if = "Option::is_none",
        rename = "icon_custom_emoji_id"
    )]
    pub icon_custom_emoji_id: Option<&'a str>
}

/// Additional parameters supported by the secondary button.
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::webapp::{
///     SecondaryButtonParams, SecondaryButtonPosition, TelegramWebApp
/// };
///
/// if let Some(app) = TelegramWebApp::instance() {
///     let params = SecondaryButtonParams {
///         common:   Default::default(),
///         position: Some(SecondaryButtonPosition::Top)
///     };
///     let _ = app.set_secondary_button_params(&params);
/// }
/// ```
#[derive(Debug, Default)]
pub struct SecondaryButtonParams<'a> {
    /// Parameters shared with the main button (text, colors, visibility, …).
    pub common:   BottomButtonParams<'a>,
    /// Placement of the secondary button relative to the main button.
    pub position: Option<SecondaryButtonPosition>
}

/// Options supported by [`crate::webapp::TelegramWebApp::open_link`].
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::webapp::{OpenLinkOptions, TelegramWebApp};
///
/// if let Some(app) = TelegramWebApp::instance() {
///     let options = OpenLinkOptions {
///         try_instant_view: Some(true),
///         try_browser:      None
///     };
///     let _ = app.open_link("https://example.com", Some(&options));
/// }
/// ```
#[derive(Debug, Default, Serialize)]
pub struct OpenLinkOptions {
    /// If `true`, attempts to open the link in Instant View mode when
    /// supported.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub try_instant_view: Option<bool>,
    /// Preferred external browser (Bot API 7.6+). Pass values like `"chrome"`,
    /// `"firefox"`, `"safari"`. Ignored by older clients.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub try_browser:      Option<String>
}

/// Options supported by [`crate::webapp::TelegramWebApp::close_with_options`].
///
/// # Examples
/// ```no_run
/// use telegram_webapp_sdk::webapp::{CloseOptions, TelegramWebApp};
///
/// if let Some(app) = TelegramWebApp::instance() {
///     let _ = app.close_with_options(&CloseOptions {
///         return_back: Some(true)
///     });
/// }
/// ```
#[derive(Debug, Default, Serialize)]
pub struct CloseOptions {
    /// If `true` and the host client is Bot API 7.6+, returns the user to the
    /// previous chat instead of just closing the mini app.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_back: Option<bool>
}

/// Background events delivered by Telegram when the Mini App runs in the
/// background.
#[derive(Clone, Copy, Debug)]
pub enum BackgroundEvent {
    /// The main button was clicked. Payload: [`JsValue::UNDEFINED`].
    MainButtonClicked,
    /// The back button was clicked. Payload: [`JsValue::UNDEFINED`].
    BackButtonClicked,
    /// The settings button was clicked. Payload: [`JsValue::UNDEFINED`].
    SettingsButtonClicked,
    /// User responded to a write access request. Payload: `bool`.
    WriteAccessRequested,
    /// User responded to a contact request. Payload: `bool`.
    ContactRequested,
    /// An invoice was closed. Payload: status string.
    InvoiceClosed,
    /// A popup was closed. Payload: object containing `button_id`.
    PopupClosed,
    /// Text was received from the QR scanner. Payload: scanned text.
    QrTextReceived,
    /// Text was read from the clipboard. Payload: clipboard text.
    ClipboardTextReceived,
    /// User picked a chat in response to `WebApp.requestChat`
    /// (Bot API 9.6+). Payload: `JsValue::UNDEFINED`.
    RequestedChatSent,
    /// `WebApp.requestChat` failed (user cancelled or Telegram error).
    /// Payload: object containing `error: String`.
    RequestedChatFailed
}

impl BackgroundEvent {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::MainButtonClicked => "mainButtonClicked",
            Self::BackButtonClicked => "backButtonClicked",
            Self::SettingsButtonClicked => "settingsButtonClicked",
            Self::WriteAccessRequested => "writeAccessRequested",
            Self::ContactRequested => "contactRequested",
            Self::InvoiceClosed => "invoiceClosed",
            Self::PopupClosed => "popupClosed",
            Self::QrTextReceived => "qrTextReceived",
            Self::ClipboardTextReceived => "clipboardTextReceived",
            Self::RequestedChatSent => "requestedChatSent",
            Self::RequestedChatFailed => "requestedChatFailed"
        }
    }
}

#[cfg(test)]
mod tests {
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

    use super::*;

    wasm_bindgen_test_configure!(run_in_browser);

    #[wasm_bindgen_test]
    fn every_background_event_maps_to_its_bridge_name() {
        let cases = [
            (BackgroundEvent::MainButtonClicked, "mainButtonClicked"),
            (BackgroundEvent::BackButtonClicked, "backButtonClicked"),
            (
                BackgroundEvent::SettingsButtonClicked,
                "settingsButtonClicked"
            ),
            (
                BackgroundEvent::WriteAccessRequested,
                "writeAccessRequested"
            ),
            (BackgroundEvent::ContactRequested, "contactRequested"),
            (BackgroundEvent::InvoiceClosed, "invoiceClosed"),
            (BackgroundEvent::PopupClosed, "popupClosed"),
            (BackgroundEvent::QrTextReceived, "qrTextReceived"),
            (
                BackgroundEvent::ClipboardTextReceived,
                "clipboardTextReceived"
            ),
            (BackgroundEvent::RequestedChatSent, "requestedChatSent"),
            (BackgroundEvent::RequestedChatFailed, "requestedChatFailed")
        ];
        for (event, name) in cases {
            assert_eq!(event.as_str(), name);
        }
    }

    #[wasm_bindgen_test]
    fn every_secondary_button_position_reads_from_the_bridge() {
        let cases = [
            ("top", SecondaryButtonPosition::Top),
            ("left", SecondaryButtonPosition::Left),
            ("bottom", SecondaryButtonPosition::Bottom),
            ("right", SecondaryButtonPosition::Right)
        ];
        for (value, expected) in cases {
            assert_eq!(
                SecondaryButtonPosition::from_js_value(&JsValue::from_str(value)),
                Some(expected)
            );
        }

        assert_eq!(
            SecondaryButtonPosition::from_js_value(&JsValue::from_str("diagonal")),
            None
        );
        assert_eq!(
            SecondaryButtonPosition::from_js_value(&JsValue::from_f64(1.0)),
            None
        );
    }

    #[wasm_bindgen_test]
    fn unregistering_an_already_unregistered_handle_never_touches_the_bridge() {
        let target = Object::new();
        let calls = js_sys::Array::new();
        let off_click = Function::new_with_args("", "this.calls.push('offClick');");
        let _ = Reflect::set(&target, &"offClick".into(), &off_click);
        let _ = Reflect::set(&target, &"calls".into(), &calls);

        let handle: EventHandle<dyn FnMut()> = EventHandle {
            target,
            method: "offClick",
            event: None,
            callback: Closure::new(|| ()),
            unregistered: true
        };
        assert!(handle.unregister().is_ok());

        let recorded: Vec<String> = calls.iter().filter_map(|value| value.as_string()).collect();
        assert!(recorded.is_empty(), "the bridge was touched: {recorded:?}");
    }

    #[wasm_bindgen_test]
    fn dropping_a_handle_whose_unregistration_throws_is_swallowed() {
        let target = Object::new();
        let calls = js_sys::Array::new();
        let off_click =
            Function::new_with_args("", "this.calls.push('offClick'); throw new Error('boom');");
        let _ = Reflect::set(&target, &"offClick".into(), &off_click);
        let _ = Reflect::set(&target, &"calls".into(), &calls);

        let handle: EventHandle<dyn FnMut()> =
            EventHandle::new(target, "offClick", None, Closure::<dyn FnMut()>::new(|| ()));
        drop(handle);

        let recorded: Vec<String> = calls.iter().filter_map(|value| value.as_string()).collect();
        assert_eq!(recorded, vec!["offClick".to_string()]);
    }

    #[wasm_bindgen_test]
    fn dropping_a_handle_whose_bridge_refuses_the_lookup_is_swallowed() {
        let target = Object::new();
        let calls = js_sys::Array::new();
        let _ = Reflect::set(&target, &"calls".into(), &calls);

        let descriptor = Object::new();
        let getter =
            Function::new_with_args("", "this.calls.push('lookup'); throw new Error('boom');");
        let _ = Reflect::set(&descriptor, &"get".into(), &getter);
        let _ = Reflect::set(&descriptor, &"configurable".into(), &JsValue::from(true));
        let _ = Reflect::define_property(&target, &"offClick".into(), &descriptor);

        let handle: EventHandle<dyn FnMut()> =
            EventHandle::new(target, "offClick", None, Closure::<dyn FnMut()>::new(|| ()));
        drop(handle);

        let recorded: Vec<String> = calls.iter().filter_map(|value| value.as_string()).collect();
        assert_eq!(recorded, vec!["lookup".to_string()]);
    }
}
