use serde::Serialize;
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum Platform {
    Macos,
    Windows,
}

pub fn current() -> Platform {
    if cfg!(target_os = "windows") {
        Platform::Windows
    } else {
        Platform::Macos
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_platform_matches_the_build_target() {
        let expected = if cfg!(target_os = "windows") {
            Platform::Windows
        } else {
            Platform::Macos
        };
        assert_eq!(current(), expected);
    }

    #[test]
    fn the_platform_serializes_in_snake_case() {
        assert_eq!(
            serde_json::to_string(&Platform::Windows).unwrap(),
            "\"windows\""
        );
        assert_eq!(
            serde_json::to_string(&Platform::Macos).unwrap(),
            "\"macos\""
        );
    }
}
