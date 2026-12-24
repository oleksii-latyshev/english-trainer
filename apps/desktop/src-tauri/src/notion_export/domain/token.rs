use crate::notion_export::error::NotionError;
use std::fmt;

const MAX_TOKEN_CHARS: usize = 200;

#[derive(Clone, PartialEq, Eq)]
pub struct NotionToken(String);

impl NotionToken {
    pub fn parse(text: &str) -> Result<Self, NotionError> {
        let token = text.trim();
        let is_header_safe = token.chars().all(|character| character.is_ascii_graphic());
        if token.is_empty() || token.len() > MAX_TOKEN_CHARS || !is_header_safe {
            return Err(NotionError::TokenShape);
        }
        Ok(Self(token.to_owned()))
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for NotionToken {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("NotionToken(hidden)")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surrounding_space_is_dropped_and_no_prefix_is_required() {
        let token = NotionToken::parse("  abc123\n").unwrap();
        assert_eq!(token.expose(), "abc123");
    }

    #[test]
    fn empty_spaced_non_ascii_and_oversized_text_is_rejected() {
        let long = "a".repeat(MAX_TOKEN_CHARS + 1);
        for text in ["", "   ", "two words", "ключ", long.as_str()] {
            assert!(NotionToken::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn debug_output_never_shows_the_token() {
        let token = NotionToken::parse("ntn_secret_value").unwrap();
        assert!(!format!("{token:?}").contains("secret"));
    }
}
