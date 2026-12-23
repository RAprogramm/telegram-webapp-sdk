// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

use js_sys::{Object, Reflect};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::window;

use super::{data::MockTelegramUser, utils::generate_mock_init_data};
use crate::{
    logger::{debug, success},
    mock::config::MockTelegramConfig
};

/// Injects a customizable mock Telegram `WebApp` environment for local
/// development.
///
/// Should be used only in `#[cfg(debug_assertions)]` environments.
///
/// # Errors
/// Returns an error when there is no browser `window` to attach the mock to, or
/// when one of the `Reflect::set` assignments on the global object is refused
/// by the JavaScript engine.
pub fn mock_telegram_webapp(config: MockTelegramConfig) -> Result<(), JsValue> {
    let win = window().ok_or_else(|| JsValue::from_str("window not available"))?;

    let telegram = Object::new();
    let webapp = Object::new();

    // === Function mocks ===
    let init_fn = Closure::<dyn Fn()>::wrap(Box::new(|| {
        debug("WebApp.init() called");
    }));
    Reflect::set(&webapp, &"init".into(), init_fn.as_ref().unchecked_ref())?;
    init_fn.forget();

    let send_data_fn = Closure::<dyn Fn(JsValue)>::wrap(Box::new(|data: JsValue| {
        debug(&format!("WebApp.sendData(): {data:?}"));
    }));
    Reflect::set(
        &webapp,
        &"sendData".into(),
        send_data_fn.as_ref().unchecked_ref()
    )?;
    send_data_fn.forget();

    let theme = theme_params_object(&config)?;

    // === Property mocks ===
    let user = config.user.unwrap_or_else(|| MockTelegramUser {
        id: 1,
        first_name: "Dev".into(),
        ..Default::default()
    });

    let auth_date = config.auth_date.unwrap_or_else(|| "1234567890".into());
    let hash = config.hash.unwrap_or_else(|| "fakehash".into());

    let init_data = generate_mock_init_data(&user, &auth_date, &hash, config.query_id.as_deref());
    Reflect::set(&webapp, &"initData".into(), &JsValue::from_str(&init_data))?;
    Reflect::set(&webapp, &"themeParams".into(), &theme)?;

    Reflect::set(
        &webapp,
        &"platform".into(),
        &JsValue::from_str(config.platform.as_deref().unwrap_or("web"))
    )?;
    Reflect::set(
        &webapp,
        &"version".into(),
        &JsValue::from_str(config.version.as_deref().unwrap_or("9.0"))
    )?;

    Reflect::set(&telegram, &"WebApp".into(), &webapp)?;
    Reflect::set(&win, &"Telegram".into(), &telegram)?;

    // === Logs ===
    success("Mock Telegram.WebApp environment injected");

    Ok(())
}

/// Builds the `themeParams` object from the mock configuration.
///
/// Every colour falls back to the default Telegram dark palette when the
/// corresponding field of `config` is `None`.
///
/// # Errors
/// Returns an error when one of the `Reflect::set` assignments on the freshly
/// created plain object is refused by the JavaScript engine.
fn theme_params_object(config: &MockTelegramConfig) -> Result<Object, JsValue> {
    let theme = Object::new();
    let colors: [(&str, Option<&str>, &str); 15] = [
        ("bg_color", config.bg_color.as_deref(), "#17212b"),
        ("text_color", config.text_color.as_deref(), "#ffffff"),
        ("hint_color", config.hint_color.as_deref(), "#888888"),
        ("link_color", config.link_color.as_deref(), "#2689bf"),
        ("button_color", config.button_color.as_deref(), "#0088cc"),
        (
            "button_text_color",
            config.button_text_color.as_deref(),
            "#ffffff"
        ),
        (
            "secondary_bg_color",
            config.secondary_bg_color.as_deref(),
            "#f0f0f0"
        ),
        (
            "header_bg_color",
            config.header_bg_color.as_deref(),
            "#1d1f21"
        ),
        (
            "bottom_bar_bg_color",
            config.bottom_bar_bg_color.as_deref(),
            "#1f2226"
        ),
        (
            "accent_text_color",
            config.accent_text_color.as_deref(),
            "#2eaee3"
        ),
        (
            "section_bg_color",
            config.section_bg_color.as_deref(),
            "#222529"
        ),
        (
            "section_header_text_color",
            config.section_header_text_color.as_deref(),
            "#c8c9cb"
        ),
        (
            "section_separator_color",
            config.section_separator_color.as_deref(),
            "#2a2c30"
        ),
        (
            "subtitle_text_color",
            config.subtitle_text_color.as_deref(),
            "#909398"
        ),
        (
            "destructive_text_color",
            config.destructive_text_color.as_deref(),
            "#e33e3e"
        )
    ];

    for (key, value, fallback) in colors {
        let value = value.unwrap_or(fallback);
        Reflect::set(&theme, &key.into(), &JsValue::from_str(value))?;
    }

    Ok(theme)
}

#[cfg(test)]
mod tests {
    use js_sys::{Function, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use super::mock_telegram_webapp;
    use crate::mock::{config::MockTelegramConfig, data::MockTelegramUser};

    wasm_bindgen_test_configure!(run_in_browser);

    fn installed_webapp() -> Option<js_sys::Object> {
        let win = window()?;
        let telegram = Reflect::get(&win, &"Telegram".into()).ok()?;
        let webapp = Reflect::get(&telegram, &"WebApp".into()).ok()?;
        webapp.dyn_into().ok()
    }

    fn webapp_property(name: &str) -> Option<JsValue> {
        installed_webapp().and_then(|webapp| Reflect::get(&webapp, &name.into()).ok())
    }

    fn string_property(name: &str) -> Option<String> {
        webapp_property(name).and_then(|value| value.as_string())
    }

    fn theme_property(key: &str) -> Option<String> {
        let theme = webapp_property("themeParams")?;
        let theme: js_sys::Object = theme.dyn_into().ok()?;
        Reflect::get(&theme, &key.into())
            .ok()
            .and_then(|value| value.as_string())
    }

    #[wasm_bindgen_test]
    fn default_config_installs_the_environment() {
        mock_telegram_webapp(MockTelegramConfig::default()).expect("install mock");

        let webapp = installed_webapp().expect("installed webapp");
        assert!(Reflect::has(&webapp, &"initData".into()).expect("has init data"));
        assert_eq!(string_property("platform").as_deref(), Some("web"));
        assert_eq!(string_property("version").as_deref(), Some("9.0"));
    }

    #[wasm_bindgen_test]
    fn default_config_installs_callable_mocks() {
        mock_telegram_webapp(MockTelegramConfig::default()).expect("install mock");

        let webapp = installed_webapp().expect("installed webapp");
        for name in ["init", "sendData"] {
            let value = Reflect::get(&webapp, &name.into()).expect("mock present");
            assert!(
                value.dyn_ref::<Function>().is_some(),
                "{name} is not a function"
            );
        }

        let init = Reflect::get(&webapp, &"init".into()).expect("init");
        let init = init.dyn_ref::<Function>().expect("init callable");
        init.call0(&webapp).expect("init runs");

        let send_data = Reflect::get(&webapp, &"sendData".into()).expect("sendData");
        let send_data = send_data.dyn_ref::<Function>().expect("sendData callable");
        send_data
            .call1(&webapp, &JsValue::from_str("payload"))
            .expect("sendData runs");
    }

    #[wasm_bindgen_test]
    fn default_config_builds_init_data_from_the_sample_user() {
        mock_telegram_webapp(MockTelegramConfig::default()).expect("install mock");

        let init_data = string_property("initData").expect("init data string");
        assert!(init_data.contains("user="), "missing user: {init_data}");
        assert!(
            init_data.contains("auth_date=1234567890"),
            "missing auth_date: {init_data}"
        );
        assert!(
            init_data.contains("hash=fakehash"),
            "missing hash: {init_data}"
        );
        assert!(!init_data.contains("query_id="), "unexpected query id");
    }

    #[wasm_bindgen_test]
    fn configured_fields_override_the_defaults() {
        let config = MockTelegramConfig {
            user: Some(MockTelegramUser {
                id: 42,
                first_name: "Mocked".into(),
                ..Default::default()
            }),
            auth_date: Some("1112223333".into()),
            hash: Some("deadbeef".into()),
            query_id: Some("inline-query".into()),
            platform: Some("tdesktop".into()),
            version: Some("8.0".into()),
            ..Default::default()
        };
        mock_telegram_webapp(config).expect("install mock");

        assert_eq!(string_property("platform").as_deref(), Some("tdesktop"));
        assert_eq!(string_property("version").as_deref(), Some("8.0"));

        let init_data = string_property("initData").expect("init data string");
        assert!(init_data.starts_with("query_id=inline-query&"));
        assert!(init_data.contains("auth_date=1112223333"));
        assert!(init_data.contains("hash=deadbeef"));
    }

    #[wasm_bindgen_test]
    fn every_theme_parameter_falls_back_to_the_dark_palette() {
        mock_telegram_webapp(MockTelegramConfig::default()).expect("install mock");

        for (key, expected) in [
            ("bg_color", "#17212b"),
            ("text_color", "#ffffff"),
            ("hint_color", "#888888"),
            ("link_color", "#2689bf"),
            ("button_color", "#0088cc"),
            ("button_text_color", "#ffffff"),
            ("secondary_bg_color", "#f0f0f0"),
            ("header_bg_color", "#1d1f21"),
            ("bottom_bar_bg_color", "#1f2226"),
            ("accent_text_color", "#2eaee3"),
            ("section_bg_color", "#222529"),
            ("section_header_text_color", "#c8c9cb"),
            ("section_separator_color", "#2a2c30"),
            ("subtitle_text_color", "#909398"),
            ("destructive_text_color", "#e33e3e")
        ] {
            assert_eq!(
                theme_property(key).as_deref(),
                Some(expected),
                "unexpected {key}"
            );
        }
    }

    #[wasm_bindgen_test]
    fn a_configured_theme_parameter_replaces_its_default() {
        let config = MockTelegramConfig {
            bg_color: Some("#010203".into()),
            accent_text_color: Some("#040506".into()),
            ..Default::default()
        };
        mock_telegram_webapp(config).expect("install mock");

        assert_eq!(theme_property("bg_color").as_deref(), Some("#010203"));
        assert_eq!(
            theme_property("accent_text_color").as_deref(),
            Some("#040506")
        );
        assert_eq!(theme_property("text_color").as_deref(), Some("#ffffff"));
    }
}
