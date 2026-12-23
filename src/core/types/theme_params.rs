// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use std::collections::HashMap;

use serde::Deserialize;
use wasm_bindgen::prelude::*;
use web_sys::{CssStyleDeclaration, HtmlElement};

use crate::logger::warn;

/// Represents all theme parameters provided by the Telegram `WebApp` API.
///
/// Each field corresponds to a CSS color value in `#RRGGBB` format.
/// When deserialized from `Telegram.WebApp.themeParams`, only the colors
/// actually present in the user’s current Telegram theme will be `Some`.
///
/// # Example
///
/// ```ignore
/// use serde_wasm_bindgen::from_value;
/// # use wasm_bindgen::JsValue;
/// # let js_value = /* obtain JS value from Telegram.WebApp.themeParams */
/// let theme: TelegramThemeParams = from_value(js_value)?;
/// theme.apply_to_root()?;
/// # Ok::<(), JsValue>(())
/// ```
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub struct TelegramThemeParams {
    /// Primary background color (`--tg-theme-bg-color`).
    pub bg_color: Option<String>,

    /// Primary text color (`--tg-theme-text-color`).
    pub text_color: Option<String>,

    /// Hint text color (`--tg-theme-hint-color`).
    pub hint_color: Option<String>,

    /// Link color (`--tg-theme-link-color`).
    pub link_color: Option<String>,

    /// Button background color (`--tg-theme-button-color`).
    pub button_color: Option<String>,

    /// Button text color (`--tg-theme-button-text-color`).
    pub button_text_color: Option<String>,

    /// Secondary background color (`--tg-theme-secondary-bg-color`).
    pub secondary_bg_color: Option<String>,

    /// Header background color (`--tg-theme-header-bg-color`).
    pub header_bg_color: Option<String>,

    /// Bottom bar background color (`--tg-theme-bottom-bar-bg-color`).
    pub bottom_bar_bg_color: Option<String>,

    /// Accent text color (`--tg-theme-accent-text-color`).
    pub accent_text_color: Option<String>,

    /// Section background color (`--tg-theme-section-bg-color`).
    pub section_bg_color: Option<String>,

    /// Section header text color (`--tg-theme-section-header-text-color`).
    pub section_header_text_color: Option<String>,

    /// Section separator color (`--tg-theme-section-separator-color`).
    pub section_separator_color: Option<String>,

    /// Subtitle text color (`--tg-theme-subtitle-text-color`).
    pub subtitle_text_color: Option<String>,

    /// Destructive action text color, e.g. “Delete”
    /// (`--tg-theme-destructive-text-color`).
    pub destructive_text_color: Option<String>
}

impl TelegramThemeParams {
    /// Converts all `Some` theme parameters into a map of CSS custom
    /// properties.
    ///
    /// # Returns
    ///
    /// A `HashMap` where each key is a CSS variable name like
    /// `"--tg-theme-bg-color"`, and the corresponding value is the `#RRGGBB`
    /// color string.
    ///
    /// # Examples
    ///
    /// ```
    /// use telegram_webapp_sdk::core::types::theme_params::TelegramThemeParams;
    /// let theme = TelegramThemeParams {
    ///     bg_color: Some("#ffffff".into()),
    ///     text_color: Some("#000000".into()),
    ///     ..Default::default()
    /// };
    /// let vars = theme.into_css_vars();
    /// assert_eq!(
    ///     vars.get("--tg-theme-bg-color"),
    ///     Some(&"#ffffff".to_string())
    /// );
    /// assert_eq!(
    ///     vars.get("--tg-theme-text-color"),
    ///     Some(&"#000000".to_string())
    /// );
    /// ```
    #[must_use]
    pub fn into_css_vars(self) -> HashMap<String, String> {
        self.css_vars_impl()
    }

    /// Returns all theme parameters as CSS custom properties without
    /// consuming `self`.
    #[must_use]
    pub fn css_vars(&self) -> HashMap<String, String> {
        self.css_vars_impl()
    }

    fn css_vars_impl(&self) -> HashMap<String, String> {
        let mut vars: HashMap<String, String> = HashMap::with_capacity(16);
        let mut push = |key: &str, value: Option<&String>| {
            if let Some(v) = value {
                vars.insert(format!("--tg-theme-{key}"), v.clone());
            }
        };

        push("bg-color", self.bg_color.as_ref());
        push("text-color", self.text_color.as_ref());
        push("hint-color", self.hint_color.as_ref());
        push("link-color", self.link_color.as_ref());
        push("button-color", self.button_color.as_ref());
        push("button-text-color", self.button_text_color.as_ref());
        push("secondary-bg-color", self.secondary_bg_color.as_ref());
        push("header-bg-color", self.header_bg_color.as_ref());
        push("bottom-bar-bg-color", self.bottom_bar_bg_color.as_ref());
        push("accent-text-color", self.accent_text_color.as_ref());
        push("section-bg-color", self.section_bg_color.as_ref());
        push(
            "section-header-text-color",
            self.section_header_text_color.as_ref()
        );
        push(
            "section-separator-color",
            self.section_separator_color.as_ref()
        );
        push("subtitle-text-color", self.subtitle_text_color.as_ref());
        push(
            "destructive-text-color",
            self.destructive_text_color.as_ref()
        );

        vars
    }

    /// Applies all CSS custom properties to the document’s root element
    /// (`:root`).
    ///
    /// This makes any CSS rules using `var(--tg-theme-…)` automatically adopt
    /// the Telegram user’s current theme colors.
    ///
    /// # Errors
    ///
    /// Returns `Err(JsValue)` if the global `window` or `document` objects are
    /// unavailable or if the document root element cannot be cast to an
    /// `HtmlElement`.
    pub fn apply_to_root(self) -> Result<(), JsValue> {
        let document = web_sys::window()
            .ok_or_else(|| JsValue::from_str("Global `window` object not available"))?
            .document()
            .ok_or_else(|| JsValue::from_str("Global `document` object not available"))?;

        // Cast the <html> element to HtmlElement to call `.style()`
        let html_el: HtmlElement = document
            .document_element()
            .ok_or_else(|| JsValue::from_str("Document root element missing"))?
            .dyn_into::<HtmlElement>()
            .map_err(|_| JsValue::from_str("Document root is not an HtmlElement"))?;

        let style: CssStyleDeclaration = html_el.style();
        for (key, val) in self.into_css_vars() {
            style.set_property(&key, &val).unwrap_or_else(|err| {
                // extract a string from the JsValue or fall back to Debug
                let err_msg = err.as_string().unwrap_or_else(|| format!("{err:?}"));
                // log via your styled logger
                warn(&format!("Failed to set CSS var {key} = {val}: {err_msg}"));
            });
        }

        Ok(())
    }

    /// Returns all non‐empty theme parameters as a vector of
    /// `(css_variable_name, color_value)` pairs.
    #[must_use]
    pub fn to_map(&self) -> Vec<(String, String)> {
        self.css_vars_impl().into_iter().collect()
    }
}

/// Applies a default (empty) set of theme parameters to the document root.
///
/// This clears any previously set `--tg-theme-*` custom properties by writing
/// only the values present in [`TelegramThemeParams::default`], which is none.
/// It is exposed to JavaScript via `wasm_bindgen`.
///
/// # Errors
///
/// Returns `Err(JsValue)` if the global `window`/`document` objects are
/// unavailable or the document root cannot be cast to an `HtmlElement`.
#[wasm_bindgen]
pub fn apply_default_theme() -> Result<(), JsValue> {
    let theme = TelegramThemeParams::default();
    theme.apply_to_root()
}

#[cfg(test)]
mod native_tests {
    use serde_json::{Value, json};

    use super::TelegramThemeParams;

    fn every_parameter() -> Value {
        json!({
            "bg_color": "#ffffff",
            "text_color": "#000000",
            "hint_color": "#777777",
            "link_color": "#0088cc",
            "button_color": "#3390ec",
            "button_text_color": "#ffffff",
            "secondary_bg_color": "#ececec",
            "header_bg_color": "#ffffff",
            "bottom_bar_bg_color": "#ffffff",
            "accent_text_color": "#3390ec",
            "section_bg_color": "#ffffff",
            "section_header_text_color": "#777777",
            "section_separator_color": "#e0e0e0",
            "subtitle_text_color": "#777777",
            "destructive_text_color": "#e53935"
        })
    }

    fn expected_names() -> Vec<String> {
        [
            "--tg-theme-bg-color",
            "--tg-theme-text-color",
            "--tg-theme-hint-color",
            "--tg-theme-link-color",
            "--tg-theme-button-color",
            "--tg-theme-button-text-color",
            "--tg-theme-secondary-bg-color",
            "--tg-theme-header-bg-color",
            "--tg-theme-bottom-bar-bg-color",
            "--tg-theme-accent-text-color",
            "--tg-theme-section-bg-color",
            "--tg-theme-section-header-text-color",
            "--tg-theme-section-separator-color",
            "--tg-theme-subtitle-text-color",
            "--tg-theme-destructive-text-color"
        ]
        .iter()
        .map(|name| (*name).to_string())
        .collect()
    }

    fn parse(payload: Value) -> TelegramThemeParams {
        serde_json::from_value(payload).expect("theme payload")
    }

    #[test]
    fn deserializes_every_theme_parameter() {
        let theme = parse(every_parameter());
        assert_eq!(theme.bg_color.as_deref(), Some("#ffffff"));
        assert_eq!(theme.text_color.as_deref(), Some("#000000"));
        assert_eq!(theme.hint_color.as_deref(), Some("#777777"));
        assert_eq!(theme.link_color.as_deref(), Some("#0088cc"));
        assert_eq!(theme.button_color.as_deref(), Some("#3390ec"));
        assert_eq!(theme.button_text_color.as_deref(), Some("#ffffff"));
        assert_eq!(theme.secondary_bg_color.as_deref(), Some("#ececec"));
        assert_eq!(theme.header_bg_color.as_deref(), Some("#ffffff"));
        assert_eq!(theme.bottom_bar_bg_color.as_deref(), Some("#ffffff"));
        assert_eq!(theme.accent_text_color.as_deref(), Some("#3390ec"));
        assert_eq!(theme.section_bg_color.as_deref(), Some("#ffffff"));
        assert_eq!(theme.section_header_text_color.as_deref(), Some("#777777"));
        assert_eq!(theme.section_separator_color.as_deref(), Some("#e0e0e0"));
        assert_eq!(theme.subtitle_text_color.as_deref(), Some("#777777"));
        assert_eq!(theme.destructive_text_color.as_deref(), Some("#e53935"));
    }

    #[test]
    fn empty_payload_leaves_every_parameter_unset() {
        let theme = parse(json!({}));
        assert_eq!(theme, TelegramThemeParams::default());
        assert!(theme.css_vars().is_empty());
    }

    #[test]
    fn partial_payload_only_fills_the_present_parameters() {
        let theme = parse(json!({ "bg_color": "#112233" }));
        assert_eq!(theme.bg_color.as_deref(), Some("#112233"));
        assert_eq!(theme.text_color, None);
        assert_eq!(theme.destructive_text_color, None);
    }

    #[test]
    fn unknown_payload_keys_are_ignored() {
        let mut payload = every_parameter();
        payload
            .as_object_mut()
            .expect("object")
            .insert("future_color".to_string(), json!("#000000"));
        let theme = parse(payload);
        assert_eq!(theme.css_vars().len(), 15);
    }

    #[test]
    fn css_vars_maps_every_present_parameter_to_a_custom_property() {
        let theme = parse(every_parameter());
        let vars = theme.css_vars();
        let mut names: Vec<String> = vars.keys().cloned().collect();
        names.sort();
        let mut expected = expected_names();
        expected.sort();
        assert_eq!(names, expected);
        assert_eq!(
            vars.get("--tg-theme-bg-color").map(String::as_str),
            Some("#ffffff")
        );
        assert_eq!(
            vars.get("--tg-theme-destructive-text-color")
                .map(String::as_str),
            Some("#e53935")
        );
    }

    #[test]
    fn css_vars_skips_parameters_the_client_did_not_send() {
        let theme = parse(json!({ "hint_color": "#abcabc" }));
        let vars = theme.css_vars();
        assert_eq!(vars.len(), 1);
        assert_eq!(
            vars.get("--tg-theme-hint-color").map(String::as_str),
            Some("#abcabc")
        );
    }

    #[test]
    fn into_css_vars_returns_the_same_map_as_css_vars() {
        let borrowed = parse(every_parameter()).css_vars();
        let owned = parse(every_parameter()).into_css_vars();
        assert_eq!(owned, borrowed);
    }

    #[test]
    fn to_map_lists_every_present_parameter_exactly_once() {
        let theme = parse(every_parameter());
        let mut pairs = theme.to_map();
        pairs.sort();
        assert_eq!(pairs.len(), 15);
        assert!(
            pairs
                .iter()
                .all(|(name, value)| name.starts_with("--tg-theme-") && value.starts_with('#'))
        );
    }

    #[test]
    fn default_theme_produces_no_css_vars_and_an_empty_map() {
        let theme = TelegramThemeParams::default();
        assert_eq!(theme.css_vars().len(), 0);
        assert_eq!(theme.to_map().len(), 0);
    }
}

#[cfg(all(test, target_arch = "wasm32"))]
mod browser_tests {
    use wasm_bindgen::JsCast;
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use super::{TelegramThemeParams, apply_default_theme};

    wasm_bindgen_test_configure!(run_in_browser);

    fn root_style() -> web_sys::CssStyleDeclaration {
        let element = window()
            .expect("window")
            .document()
            .expect("document")
            .document_element()
            .expect("document element");
        let html = element.dyn_ref::<web_sys::HtmlElement>().expect("html");
        html.style()
    }

    #[wasm_bindgen_test]
    fn apply_to_root_writes_the_theme_custom_properties() {
        let theme = TelegramThemeParams {
            bg_color: Some("#ffffff".into()),
            text_color: Some("#000000".into()),
            ..Default::default()
        };
        theme.apply_to_root().expect("apply to root");

        let style = root_style();
        assert_eq!(
            style
                .get_property_value("--tg-theme-bg-color")
                .expect("get bg")
                .as_str(),
            "#ffffff"
        );
        assert_eq!(
            style
                .get_property_value("--tg-theme-text-color")
                .expect("get text")
                .as_str(),
            "#000000"
        );

        let _ = style.remove_property("--tg-theme-bg-color");
        let _ = style.remove_property("--tg-theme-text-color");
    }

    #[wasm_bindgen_test]
    fn apply_to_root_writes_nothing_for_an_empty_theme() {
        let theme = TelegramThemeParams::default();
        theme.apply_to_root().expect("apply empty");
        let style = root_style();
        assert!(
            style
                .get_property_value("--tg-theme-link-color")
                .expect("get link")
                .is_empty()
        );
    }

    #[wasm_bindgen_test]
    fn apply_default_theme_leaves_the_root_untouched() {
        apply_default_theme().expect("apply default theme");
        let style = root_style();
        assert!(
            style
                .get_property_value("--tg-theme-bg-color")
                .expect("get bg")
                .is_empty()
        );
    }
}
