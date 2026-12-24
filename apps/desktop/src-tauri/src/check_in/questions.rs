use super::breakpoints::Breakpoint;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppKind {
    Editor,
    Terminal,
    Browser,
    Chat,
    Meeting,
    Docs,
    Design,
    Other,
}

const EDITORS: &[&str] = &[
    "com.microsoft.vscode",
    "com.microsoft.vscodeinsiders",
    "com.todesktop.230313mzl4w4u92",
    "com.exafunction.windsurf",
    "dev.zed.zed",
    "com.apple.dt.xcode",
    "com.sublimetext.4",
    "com.panic.nova",
    "com.google.android.studio",
];
const EDITOR_FAMILIES: &[&str] = &["com.jetbrains."];

const TERMINALS: &[&str] = &[
    "com.apple.terminal",
    "com.googlecode.iterm2",
    "dev.warp.warp-stable",
    "com.mitchellh.ghostty",
    "net.kovidgoyal.kitty",
    "org.alacritty",
    "com.github.wez.wezterm",
];

const BROWSERS: &[&str] = &[
    "com.apple.safari",
    "org.mozilla.firefox",
    "company.thebrowser.browser",
    "com.microsoft.edgemac",
    "com.brave.browser",
    "com.operasoftware.opera",
    "com.vivaldi.vivaldi",
    "app.zen-browser.zen",
];
const BROWSER_FAMILIES: &[&str] = &["com.google.chrome"];

const CHATS: &[&str] = &[
    "com.tinyspeck.slackmacgap",
    "ru.keepcoder.telegram",
    "com.tdesktop.telegram",
    "com.hnc.discord",
    "net.whatsapp.whatsapp",
    "com.apple.mobilesms",
    "com.microsoft.teams",
    "com.microsoft.teams2",
];

const MEETINGS: &[&str] = &[
    "us.zoom.xos",
    "com.apple.facetime",
    "com.cisco.webexmeetingsapp",
    "com.webex.meetingmanager",
];

const DOCS: &[&str] = &[
    "com.apple.notes",
    "md.obsidian",
    "notion.id",
    "com.microsoft.word",
    "com.apple.iwork.pages",
    "com.apple.textedit",
    "net.shinyfrog.bear",
];

const DESIGN: &[&str] = &[
    "com.figma.desktop",
    "com.bohemiancoding.sketch3",
    "com.adobe.photoshop",
    "com.adobe.illustrator",
    "com.adobe.indesign",
    "com.pixelmatorteam.pixelmator.x",
    "com.seriflabs.affinitydesigner2",
];

pub fn app_kind(bundle_id: &str) -> AppKind {
    let id = bundle_id.trim().to_ascii_lowercase();
    let listed = |ids: &[&str]| ids.contains(&id.as_str());
    let in_family = |families: &[&str]| families.iter().any(|family| id.starts_with(family));
    if listed(EDITORS) || in_family(EDITOR_FAMILIES) {
        AppKind::Editor
    } else if listed(TERMINALS) {
        AppKind::Terminal
    } else if listed(BROWSERS) || in_family(BROWSER_FAMILIES) {
        AppKind::Browser
    } else if listed(CHATS) {
        AppKind::Chat
    } else if listed(MEETINGS) {
        AppKind::Meeting
    } else if listed(DOCS) {
        AppKind::Docs
    } else if listed(DESIGN) {
        AppKind::Design
    } else {
        AppKind::Other
    }
}

fn kind_questions(kind: AppKind) -> &'static [&'static str] {
    match kind {
        AppKind::Editor => &[
            "You're in the editor — what are you fixing and why?",
            "You're in the editor — what are you building, and what's the next step?",
        ],
        AppKind::Terminal => &[
            "You're in the terminal — what are you running, and what do you expect to see?",
            "You're in the terminal — what just went wrong or worked?",
        ],
        AppKind::Browser => &[
            "You're in the browser — what are you looking for, and why?",
            "You're reading in the browser — what have you found out so far?",
        ],
        AppKind::Chat => &[
            "You're in a chat — what is the conversation about, and what will you reply?",
            "You're in a chat — who needs something from you, and what is it?",
        ],
        AppKind::Meeting => &[
            "You're in a call app — what is this call about, and what do you want from it?",
            "You're in a call app — what did the last call decide, and what's next?",
        ],
        AppKind::Docs => &[
            "You're writing — what is this document for, and who will read it?",
            "You're in your notes — what are you trying to pin down?",
        ],
        AppKind::Design => &[
            "You're in a design tool — what are you designing, and what's the hard part?",
            "You're in a design tool — what did you just change, and why?",
        ],
        AppKind::Other => &[],
    }
}

fn breakpoint_questions(breakpoint: Breakpoint) -> &'static [&'static str] {
    match breakpoint {
        Breakpoint::CallEnded => &[
            "Back from a call — what was decided?",
            "Just out of a call — what happens next, and who does it?",
        ],
        Breakpoint::BackFromIdle => &[
            "Welcome back — what were you doing before the break, and what's next?",
            "Back at your desk — what are you picking up now?",
        ],
        Breakpoint::AppSwitch => &[
            "You've just switched tasks — what did you finish, and what's next?",
            "Something new? Say what you're switching to and why.",
        ],
        Breakpoint::DayStart => &[
            "Start of the day — what's the plan for today?",
            "Start of the day — what is the one thing you want to finish today?",
        ],
    }
}

pub fn self_talk_question(
    breakpoint: Breakpoint,
    app_kind: Option<AppKind>,
    turn: usize,
) -> &'static str {
    let by_kind = match (breakpoint, app_kind) {
        (Breakpoint::CallEnded, _) | (_, None) => &[][..],
        (_, Some(kind)) => kind_questions(kind),
    };
    let questions = if by_kind.is_empty() {
        breakpoint_questions(breakpoint)
    } else {
        by_kind
    };
    questions[turn % questions.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_BREAKPOINTS: [Breakpoint; 4] = [
        Breakpoint::BackFromIdle,
        Breakpoint::CallEnded,
        Breakpoint::AppSwitch,
        Breakpoint::DayStart,
    ];

    #[test]
    fn bundle_ids_map_to_a_small_set_of_kinds() {
        assert_eq!(app_kind("com.microsoft.VSCode"), AppKind::Editor);
        assert_eq!(app_kind("com.jetbrains.intellij"), AppKind::Editor);
        assert_eq!(app_kind("com.apple.dt.Xcode"), AppKind::Editor);
        assert_eq!(app_kind("com.googlecode.iterm2"), AppKind::Terminal);
        assert_eq!(app_kind("com.apple.Terminal"), AppKind::Terminal);
        assert_eq!(app_kind("com.google.Chrome.canary"), AppKind::Browser);
        assert_eq!(app_kind("com.apple.Safari"), AppKind::Browser);
        assert_eq!(app_kind("com.tinyspeck.slackmacgap"), AppKind::Chat);
        assert_eq!(app_kind("ru.keepcoder.Telegram"), AppKind::Chat);
        assert_eq!(app_kind("us.zoom.xos"), AppKind::Meeting);
        assert_eq!(app_kind("md.obsidian"), AppKind::Docs);
        assert_eq!(app_kind("com.figma.Desktop"), AppKind::Design);
        assert_eq!(app_kind("com.apple.finder"), AppKind::Other);
        assert_eq!(app_kind(""), AppKind::Other);
    }

    #[test]
    fn with_the_switch_off_the_breakpoint_chooses_the_question() {
        assert_eq!(
            self_talk_question(Breakpoint::CallEnded, None, 0),
            "Back from a call — what was decided?"
        );
        assert_eq!(
            self_talk_question(Breakpoint::DayStart, None, 0),
            "Start of the day — what's the plan for today?"
        );
        for breakpoint in ALL_BREAKPOINTS {
            assert_eq!(
                self_talk_question(breakpoint, None, 0),
                breakpoint_questions(breakpoint)[0]
            );
            assert_ne!(
                self_talk_question(breakpoint, None, 0),
                self_talk_question(breakpoint, None, 1)
            );
        }
    }

    #[test]
    fn with_the_switch_on_the_app_kind_chooses_the_question() {
        assert_eq!(
            self_talk_question(Breakpoint::BackFromIdle, Some(AppKind::Editor), 0),
            "You're in the editor — what are you fixing and why?"
        );
        assert_eq!(
            self_talk_question(Breakpoint::AppSwitch, Some(AppKind::Chat), 2),
            kind_questions(AppKind::Chat)[0]
        );
        assert_eq!(
            self_talk_question(Breakpoint::DayStart, Some(AppKind::Browser), 1),
            kind_questions(AppKind::Browser)[1]
        );
    }

    #[test]
    fn a_call_that_just_ended_and_an_unknown_app_keep_the_breakpoint_question() {
        assert_eq!(
            self_talk_question(Breakpoint::CallEnded, Some(AppKind::Editor), 0),
            "Back from a call — what was decided?"
        );
        assert_eq!(
            self_talk_question(Breakpoint::BackFromIdle, Some(AppKind::Other), 1),
            breakpoint_questions(Breakpoint::BackFromIdle)[1]
        );
    }

    #[test]
    fn every_kind_but_other_has_questions_and_none_names_an_app() {
        let kinds = [
            AppKind::Editor,
            AppKind::Terminal,
            AppKind::Browser,
            AppKind::Chat,
            AppKind::Meeting,
            AppKind::Docs,
            AppKind::Design,
        ];
        let named = [
            "Slack", "Telegram", "Zoom", "Chrome", "Safari", "Xcode", "Figma",
        ];
        for kind in kinds {
            assert!(!kind_questions(kind).is_empty());
            for question in kind_questions(kind) {
                assert!(named.iter().all(|name| !question.contains(name)));
            }
        }
    }
}
