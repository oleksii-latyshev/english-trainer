use super::error::WordCaptureError;
use crate::learning::PhraseCardRecord;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

pub const DEFAULT_SHORTCUT: &str = "Control+Alt+E";
const MAX_CONTEXT_CHARS: usize = 300;
const MAX_SELECTION_CHARS: usize = 2_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WordCaptureSettings {
    pub enabled: bool,
    pub shortcut: String,
}

impl Default for WordCaptureSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            shortcut: DEFAULT_SHORTCUT.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WordCaptureOverview {
    pub settings: WordCaptureSettings,
    pub supported: bool,
    pub access_granted: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum CaptureAccess {
    Granted,
    Needed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct WordCapture {
    pub id: u32,
    pub text: String,
    pub context: String,
    pub access: CaptureAccess,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct SavedWord {
    pub card: PhraseCardRecord,
    pub already_saved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RawSelection {
    pub selected: String,
    pub surrounding: Option<String>,
}

const MODIFIERS: [&str; 4] = ["Control", "Alt", "Shift", "Super"];

fn modifier(token: &str) -> Option<&'static str> {
    match token.to_ascii_lowercase().as_str() {
        "control" | "ctrl" => Some("Control"),
        "alt" | "option" => Some("Alt"),
        "shift" => Some("Shift"),
        "super" | "cmd" | "command" => Some("Super"),
        _ => None,
    }
}

fn key(token: &str) -> Option<String> {
    if token.eq_ignore_ascii_case("space") {
        return Some("Space".to_string());
    }
    let mut characters = token.chars();
    match (characters.next(), characters.next()) {
        (Some(character), None) if character.is_ascii_alphanumeric() => {
            Some(character.to_ascii_uppercase().to_string())
        }
        _ => None,
    }
}

pub fn normalize_shortcut(raw: &str) -> Result<String, WordCaptureError> {
    let mut modifiers = Vec::new();
    let mut pressed = None;
    for token in raw.split('+').map(str::trim) {
        if let Some(name) = modifier(token) {
            if modifiers.contains(&name) {
                return Err(WordCaptureError::InvalidShortcut);
            }
            modifiers.push(name);
        } else if pressed.is_none() {
            pressed = Some(key(token).ok_or(WordCaptureError::InvalidShortcut)?);
        } else {
            return Err(WordCaptureError::InvalidShortcut);
        }
    }
    let pressed = pressed.ok_or(WordCaptureError::InvalidShortcut)?;
    if !modifiers
        .iter()
        .any(|name| matches!(*name, "Control" | "Alt" | "Super"))
    {
        return Err(WordCaptureError::InvalidShortcut);
    }
    let mut parts: Vec<String> = MODIFIERS
        .iter()
        .filter(|name| modifiers.contains(name))
        .map(|name| name.to_string())
        .collect();
    parts.push(pressed);
    Ok(parts.join("+"))
}

pub fn captured_text(selected: &str) -> String {
    let collapsed = selected
        .chars()
        .take(MAX_SELECTION_CHARS)
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    collapsed
        .trim_matches(|character: char| {
            !character.is_alphanumeric() && !matches!(character, '\'' | '’' | '-')
        })
        .trim_matches(|character: char| matches!(character, '\'' | '’'))
        .to_string()
}

pub fn sentence_around(surrounding: &str, text: &str) -> String {
    if text.is_empty() {
        return String::new();
    }
    let flat = surrounding.split_whitespace().collect::<Vec<_>>().join(" ");
    let Some(start) = flat.find(text) else {
        return String::new();
    };
    let end = start + text.len();
    let is_boundary = |character: char| matches!(character, '.' | '!' | '?' | '\n');
    let sentence_start = flat[..start]
        .rfind(is_boundary)
        .map(|index| index + 1)
        .unwrap_or(0);
    let sentence_end = flat[end..]
        .find(is_boundary)
        .map(|index| end + index + 1)
        .unwrap_or(flat.len());
    let sentence = flat[sentence_start..sentence_end].trim();
    if sentence == text || sentence.chars().count() > MAX_CONTEXT_CHARS {
        return String::new();
    }
    sentence.to_string()
}

pub fn capture(id: u32, selection: Option<RawSelection>) -> WordCapture {
    let Some(selection) = selection else {
        return WordCapture {
            id,
            text: String::new(),
            context: String::new(),
            access: CaptureAccess::Needed,
        };
    };
    let text = captured_text(&selection.selected);
    let context = selection
        .surrounding
        .map(|surrounding| sentence_around(&surrounding, &text))
        .unwrap_or_default();
    WordCapture {
        id,
        text,
        context,
        access: CaptureAccess::Granted,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcuts_are_written_one_way() {
        assert_eq!(normalize_shortcut("alt+ctrl+e").unwrap(), "Control+Alt+E");
        assert_eq!(
            normalize_shortcut("Cmd + Shift + 7").unwrap(),
            "Shift+Super+7"
        );
        assert_eq!(normalize_shortcut("Option+space").unwrap(), "Alt+Space");
    }

    #[test]
    fn a_shortcut_needs_one_key_and_a_real_modifier() {
        for raw in [
            "E",
            "Shift+E",
            "Control+Alt",
            "Control+E+F",
            "Control+Control+E",
            "Control+F5",
            "",
        ] {
            assert!(normalize_shortcut(raw).is_err(), "{raw} should be refused");
        }
    }

    #[test]
    fn a_selection_is_trimmed_to_the_words() {
        assert_eq!(captured_text("  “ballpark\n figure,”  "), "ballpark figure");
        assert_eq!(captured_text("'circle back'"), "circle back");
        assert_eq!(captured_text("don't"), "don't");
        assert_eq!(captured_text("..."), "");
    }

    #[test]
    fn the_sentence_around_the_selection_becomes_the_context() {
        let text = "Thanks. Can you give me a ballpark figure for the migration? It can be rough.";
        assert_eq!(
            sentence_around(text, "ballpark figure"),
            "Can you give me a ballpark figure for the migration?"
        );
        assert_eq!(sentence_around(text, "missing"), "");
        assert_eq!(sentence_around("ballpark figure", "ballpark figure"), "");
        assert_eq!(sentence_around(&"word ".repeat(200), "word"), "");
    }

    #[test]
    fn no_selection_means_access_is_needed() {
        assert_eq!(capture(3, None).access, CaptureAccess::Needed);
        let granted = capture(
            4,
            Some(RawSelection {
                selected: "ballpark figure".into(),
                surrounding: Some("Give me a ballpark figure. Thanks.".into()),
            }),
        );
        assert_eq!(granted.text, "ballpark figure");
        assert_eq!(granted.context, "Give me a ballpark figure.");
        assert_eq!(granted.access, CaptureAccess::Granted);
    }
}
