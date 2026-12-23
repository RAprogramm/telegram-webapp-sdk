// SPDX-FileCopyrightText: 2025 RAprogramm <andrey.rozanov.vl@gmail.com>
// SPDX-License-Identifier: MIT

#[cfg(debug_assertions)]
use web_sys::console;

/// Internal helper for styled log output.
#[cfg_attr(not(debug_assertions), allow(unused_variables))]
fn styled_log(level: &str, emoji: &str, color: &str, msg: &str) {
    #[cfg(debug_assertions)]
    {
        let prefix = format!("%c[SDK] {} {}", emoji, level.to_uppercase());
        let style = format!("color: {color}; font-weight: bold");
        console::log_3(&prefix.into(), &style.into(), &msg.into());
    }
}

/// Logs a success message (✅ Green).
pub fn success(msg: &str) {
    styled_log("success", "✅", "lightgreen", msg);
}

/// Logs an error message (❌ Red).
pub fn error(msg: &str) {
    styled_log("error", "❌", "red", msg);
}

/// Logs a warning message (⚠️ Orange).
pub fn warn(msg: &str) {
    styled_log("warn", "⚠️", "orange", msg);
}

/// Logs an info message (ℹ️ Blue).
pub fn info(msg: &str) {
    styled_log("info", "ℹ️", "#3399ff", msg);
}

/// Logs a debug message (🔧 Gray).
pub fn debug(msg: &str) {
    styled_log("debug", "🔧", "#888", msg);
}

/// Logs a trace message (📍 Light Gray).
pub fn trace(msg: &str) {
    styled_log("trace", "📍", "#aaa", msg);
}

#[cfg(all(test, target_arch = "wasm32"))]
mod tests {
    use js_sys::{Array, Function, Reflect};
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};
    use web_sys::window;

    use super::{debug, error, info, success, trace, warn};

    wasm_bindgen_test_configure!(run_in_browser);

    const ROWS: [(&str, &str, fn(&str), &str); 6] = [
        ("SUCCESS", "lightgreen", success, "done"),
        ("ERROR", "red", error, "broken"),
        ("WARN", "orange", warn, "careful"),
        ("INFO", "#3399ff", info, "fyi"),
        ("DEBUG", "#888", debug, "step"),
        ("TRACE", "#aaa", trace, "detail")
    ];

    fn console_object() -> js_sys::Object {
        Reflect::get(&window().expect("window"), &"console".into())
            .expect("console")
            .dyn_into::<js_sys::Object>()
            .expect("console is an object")
    }

    fn capture_lines() -> (Array, js_sys::Object) {
        let console = console_object();
        let original = Reflect::get(&console, &"log".into())
            .expect("original logger")
            .dyn_into::<js_sys::Object>()
            .expect("console.log is a function");
        let lines = Array::new();
        let _ = Reflect::set(&console, &"captured".into(), &lines);
        let capture = Function::new_with_args(
            "prefix, style, message",
            "this.captured.push(String(prefix) + '|' + String(style) + '|' + String(message));"
        );
        let _ = Reflect::set(&console, &"log".into(), &capture);
        (lines, original)
    }

    fn restore_logger(original: &js_sys::Object) {
        let console = console_object();
        let _ = Reflect::set(&console, &"log".into(), original);
        let _ = Reflect::set(&console, &"captured".into(), &JsValue::UNDEFINED);
    }

    #[wasm_bindgen_test]
    fn every_level_writes_a_styled_console_line() {
        let (lines, original) = capture_lines();

        for (_, _, log, message) in ROWS {
            log(message);
        }

        restore_logger(&original);

        let written: Vec<String> = lines.iter().filter_map(|value| value.as_string()).collect();
        assert_eq!(written.len(), ROWS.len(), "captured lines: {written:?}");
        for (index, (level, color, _, message)) in ROWS.iter().enumerate() {
            let row = &written[index];
            assert!(
                row.starts_with(&format!("%c[SDK] ")),
                "missing the styled prefix in {row}"
            );
            assert!(row.contains(level), "expected {level} in {row}");
            assert!(
                row.contains(&format!("|color: {color}; font-weight: bold|")),
                "expected the {color} style in {row}"
            );
            assert!(row.ends_with(message), "expected {message} in {row}");
        }
    }
}
