use serde_json::Value;

use crate::domain::model::picked_element::PickedElement;
use crate::domain::model::preview_pick::PreviewPick;
use crate::domain::model::preview_rect::PreviewRect;
use crate::domain::types::run_error::RunError;

/// Largest payload a page may send (bytes of its JSON).
pub(crate) const MAX_PAYLOAD: usize = 64 * 1024;
const MAX_SELECTOR: usize = 1000;
const MAX_TAG: usize = 64;
const MAX_ID: usize = 200;
const MAX_CLASSES: usize = 30;
const MAX_CLASS: usize = 100;
const MAX_TEXT: usize = 200;
const MAX_URL: usize = 2048;
const MAX_SOURCE: usize = 500;

/// A pick a previewed page sent (`{kind: "element" | "region" | "cancel", …}`, see
/// `picker.js`), checked: untrusted input from any script of the page. Texts are cut to their
/// caps and kept on one line; the rest is refused when malformed. Nothing in it is a path or an
/// image: snapshots are taken natively.
pub(crate) fn pick_payload(payload: &Value) -> Result<PreviewPick, RunError> {
    let size = serde_json::to_vec(payload).map_or(usize::MAX, |bytes| bytes.len());
    if size > MAX_PAYLOAD {
        return Err(RunError::InvalidPick(format!("{size} bytes")));
    }
    match payload.get("kind").and_then(Value::as_str) {
        Some("cancel") => Ok(PreviewPick::Cancelled),
        Some("region") => Ok(PreviewPick::Region {
            rect: rect(payload.get("rect"))?,
            url: text(payload.get("url"), MAX_URL),
        }),
        Some("element") => {
            let selector = text(payload.get("selector"), MAX_SELECTOR);
            if selector.is_empty() {
                return Err(RunError::InvalidPick(
                    "an element without selector".to_owned(),
                ));
            }
            let classes = payload
                .get("classes")
                .and_then(Value::as_array)
                .map(|classes| {
                    classes
                        .iter()
                        .take(MAX_CLASSES)
                        .map(|class| text(Some(class), MAX_CLASS))
                        .filter(|class| !class.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            let element_id = Some(text(payload.get("id"), MAX_ID)).filter(|id| !id.is_empty());
            Ok(PreviewPick::Element {
                element: PickedElement {
                    selector,
                    tag: text(payload.get("tag"), MAX_TAG),
                    element_id,
                    classes,
                    rect: rect(payload.get("rect"))?,
                    text: text(payload.get("text"), MAX_TEXT),
                    source: source(payload.get("source")),
                },
                url: text(payload.get("url"), MAX_URL),
            })
        }
        _ => Err(RunError::InvalidPick("unknown kind".to_owned())),
    }
}

/// A string field on one line, at most `max` characters; anything else is empty.
fn text(value: Option<&Value>, max: usize) -> String {
    value
        .and_then(Value::as_str)
        .unwrap_or_default()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect()
}

fn rect(value: Option<&Value>) -> Result<PreviewRect, RunError> {
    let number = |key: &str| {
        value
            .and_then(|rect| rect.get(key))
            .and_then(Value::as_f64)
            .ok_or_else(|| RunError::InvalidPick(format!("rect without `{key}`")))
    };
    PreviewRect::new(
        number("x")?,
        number("y")?,
        number("width")?,
        number("height")?,
    )
}

/// The source location the picker found: `{kind, value}` where value is a string or React 18's
/// `{fileName, lineNumber, columnNumber}`.
fn source(value: Option<&Value>) -> Option<String> {
    let value = value?.get("value")?;
    let location = match value {
        Value::String(_) => text(Some(value), MAX_SOURCE),
        Value::Object(fields) => {
            let file = text(fields.get("fileName"), MAX_SOURCE);
            let line = fields.get("lineNumber").and_then(Value::as_u64);
            let column = fields.get("columnNumber").and_then(Value::as_u64);
            match (line, column) {
                (Some(line), Some(column)) => format!("{file}:{line}:{column}"),
                (Some(line), None) => format!("{file}:{line}"),
                _ => file,
            }
        }
        _ => String::new(),
    };
    let location: String = location.chars().take(MAX_SOURCE).collect();
    (!location.is_empty()).then_some(location)
}
