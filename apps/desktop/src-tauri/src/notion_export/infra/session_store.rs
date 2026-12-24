use crate::conversation::SessionStore;
use crate::learning::session_stats::count_words;
use crate::mistakes::{turn_question, RuleKey};
use crate::notion_export::{
    domain::{
        EntryStatus, ExportData, MistakeExport, NotionConnection, PhraseExport, ProfileSummary,
        RuleCount, TalkExport,
    },
    error::NotionError,
    ports::{ExportStore, SentRow},
};
use crate::progress::{words_per_minute, TimedAnswer};
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::BTreeMap;

const MS_PER_MINUTE: f64 = 60_000.0;

pub struct SessionExportStore {
    sessions: SessionStore,
}

impl SessionExportStore {
    pub fn new(sessions: SessionStore) -> Self {
        Self { sessions }
    }

    fn run<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> rusqlite::Result<T>,
    ) -> Result<T, NotionError> {
        self.sessions
            .with_connection(work)
            .map_err(|_| NotionError::Storage)
    }
}

fn to_id(value: i64) -> u64 {
    u64::try_from(value).unwrap_or(0)
}

struct TalkRow {
    id: i64,
    topic: String,
    date: String,
    mode: &'static str,
    active_ms: i64,
    is_retelling: bool,
}

fn talk_mode(
    practice_mode: &str,
    is_retelling: bool,
    is_interview: bool,
    is_drill: bool,
) -> &'static str {
    if is_retelling {
        "Retelling"
    } else if is_interview {
        "Mock interview"
    } else if is_drill {
        "Mistake practice"
    } else {
        match practice_mode {
            "text_chat" => "Text chat",
            "write_then_speak" => "Write, then speak",
            _ => "Voice",
        }
    }
}

fn read_talk(connection: &Connection, row: TalkRow) -> rusqlite::Result<TalkExport> {
    let answers: Vec<(String, Option<i64>)> = connection
        .prepare(
            "SELECT user_transcript, answer_duration_ms FROM turns
             WHERE session_id = ?1 AND TRIM(user_transcript) != '' ORDER BY sequence",
        )?
        .query_map([row.id], |turn| Ok((turn.get(0)?, turn.get(1)?)))?
        .collect::<Result<_, _>>()?;
    let timed: Vec<TimedAnswer> = answers
        .iter()
        .filter_map(|(transcript, duration)| {
            Some(TimedAnswer {
                words: count_words(transcript),
                duration_ms: u64::try_from((*duration)?).ok()?,
            })
        })
        .collect();
    let corrections = connection
        .prepare(
            "SELECT m.original_example, m.corrected_example
             FROM mistake_occurrences o JOIN mistakes m ON m.id = o.mistake_id
             WHERE o.session_id = ?1 ORDER BY o.sequence LIMIT 5",
        )?
        .query_map([row.id], |pair| Ok((pair.get(0)?, pair.get(1)?)))?
        .collect::<Result<_, _>>()?;
    Ok(TalkExport {
        session_id: to_id(row.id),
        topic: row.topic,
        date: row.date,
        mode: row.mode,
        minutes: (row.active_ms as f64 / MS_PER_MINUTE * 10.0).round() / 10.0,
        words_per_minute: (!row.is_retelling)
            .then(|| words_per_minute(&timed))
            .flatten(),
        answers: u32::try_from(answers.len()).unwrap_or(u32::MAX),
        corrections,
    })
}

fn read_talks(connection: &Connection) -> rusqlite::Result<Vec<TalkExport>> {
    let rows: Vec<TalkRow> = connection
        .prepare(
            "SELECT s.id,
                    COALESCE(NULLIF(TRIM(s.topic_custom), ''), s.topic_label, 'Free conversation'),
                    date(s.started_at / 1000, 'unixepoch', 'localtime'),
                    COALESCE(s.practice_mode, 'voice'),
                    s.mode = 'retelling',
                    s.interview_plan IS NOT NULL,
                    COALESCE(s.is_mistake_practice, 0),
                    COALESCE(s.active_duration_ms, 0)
             FROM sessions s
             WHERE s.ended_at IS NOT NULL AND EXISTS (
                 SELECT 1 FROM turns t
                 WHERE t.session_id = s.id AND TRIM(t.user_transcript) != '')
             ORDER BY s.id",
        )?
        .query_map([], |row| {
            let practice_mode: String = row.get(3)?;
            let is_retelling = row.get(4)?;
            Ok(TalkRow {
                id: row.get(0)?,
                topic: row.get(1)?,
                date: row.get(2)?,
                mode: talk_mode(&practice_mode, is_retelling, row.get(5)?, row.get(6)?),
                active_ms: row.get(7)?,
                is_retelling,
            })
        })?
        .collect::<Result<_, _>>()?;
    rows.into_iter()
        .map(|row| read_talk(connection, row))
        .collect()
}

fn category_label(category: &str) -> String {
    let spaced = category.replace('_', " ");
    let mut characters = spaced.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(characters).collect()
    })
}

fn read_mistakes(connection: &Connection) -> rusqlite::Result<Vec<MistakeExport>> {
    let mut statement = connection.prepare(
        "SELECT m.normalized_key, m.original_example, m.corrected_example, m.explanation,
                m.rule_key, m.category, m.status, m.ladder_step, m.fixed_at IS NOT NULL,
                m.times_seen,
                date(m.last_seen_at / 1000, 'unixepoch', 'localtime'),
                date(m.next_review_at / 1000, 'unixepoch', 'localtime'),
                o.session_id, o.sequence, t.user_transcript
         FROM mistakes m
         LEFT JOIN mistake_occurrences o ON o.id = (
             SELECT id FROM mistake_occurrences WHERE mistake_id = m.id
             ORDER BY created_at DESC, id DESC LIMIT 1)
         LEFT JOIN turns t ON t.session_id = o.session_id AND t.sequence = o.sequence
         ORDER BY m.id",
    )?;
    let rows = statement.query_map([], |row| {
        let rule: Option<String> = row.get(4)?;
        let category: String = row.get(5)?;
        let status: String = row.get(6)?;
        let step: i64 = row.get(7)?;
        let occurrence: Option<(i64, i64)> = row
            .get::<_, Option<i64>>(12)?
            .zip(row.get::<_, Option<i64>>(13)?);
        let export = MistakeExport {
            normalized_key: row.get(0)?,
            said: row.get(1)?,
            better: row.get(2)?,
            why: row.get(3)?,
            question: String::new(),
            answer: row.get::<_, Option<String>>(14)?.unwrap_or_default(),
            rule_title: rule
                .as_deref()
                .and_then(RuleKey::parse)
                .map(|key| key.info().title),
            category: category_label(&category),
            status: EntryStatus::of_mistake(&status, step, row.get(8)?),
            step,
            times_seen: row.get(9)?,
            last_seen: row.get(10)?,
            next_review: row.get(11)?,
            session_id: occurrence.map(|(session_id, _)| to_id(session_id)),
        };
        Ok((export, occurrence))
    })?;
    rows.map(|row| {
        let (mut export, occurrence) = row?;
        if let Some((session_id, sequence)) = occurrence {
            export.question = turn_question(connection, session_id, sequence)?;
        }
        Ok(export)
    })
    .collect()
}

fn read_phrases(connection: &Connection) -> rusqlite::Result<Vec<PhraseExport>> {
    connection
        .prepare(
            "SELECT p.normalized_phrase, p.phrase, p.meaning_or_note, t.user_transcript, p.status,
                    date(p.next_review_at / 1000, 'unixepoch', 'localtime'),
                    date(p.created_at / 1000, 'unixepoch', 'localtime'),
                    p.session_id
             FROM phrase_cards p
             LEFT JOIN turns t ON t.session_id = p.session_id AND t.sequence = p.sequence
             ORDER BY p.id",
        )?
        .query_map([], |row| {
            let status: String = row.get(4)?;
            Ok(PhraseExport {
                normalized_phrase: row.get(0)?,
                phrase: row.get(1)?,
                meaning: row.get(2)?,
                example: row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                status: EntryStatus::of_phrase(&status),
                next_review: row.get(5)?,
                added: row.get(6)?,
                session_id: row.get::<_, Option<i64>>(7)?.map(to_id),
            })
        })?
        .collect()
}

fn read_profile(connection: &Connection, data: &ExportData) -> rusqlite::Result<ProfileSummary> {
    let (goals, role, stack) = connection
        .query_row(
            "SELECT goals, role, stack FROM personal_profile WHERE id = 1",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?
        .unwrap_or_default();
    let mut open: BTreeMap<&'static str, u32> = BTreeMap::new();
    for mistake in &data.mistakes {
        if matches!(mistake.status, EntryStatus::New | EntryStatus::Learning) {
            if let Some(title) = mistake.rule_title {
                *open.entry(title).or_default() += 1;
            }
        }
    }
    Ok(ProfileSummary {
        goals,
        role,
        stack,
        open_rules: open
            .into_iter()
            .map(|(title, open)| RuleCount { title, open })
            .collect(),
        talks: u32::try_from(data.talks.len()).unwrap_or(u32::MAX),
        minutes: data.talks.iter().map(|talk| talk.minutes).sum(),
    })
}

fn read_connection(connection: &Connection) -> rusqlite::Result<Option<NotionConnection>> {
    connection
        .query_row(
            "SELECT folder_page_id, folder_title, workspace_name, mistakes_source_id,
                    phrases_source_id, talks_source_id, profile_page_id, last_synced_at, last_error
             FROM notion_connection WHERE id = 1",
            [],
            |row| {
                Ok(NotionConnection {
                    folder_page_id: row.get(0)?,
                    folder_title: row.get(1)?,
                    workspace_name: row.get(2)?,
                    mistakes_source_id: row.get(3)?,
                    phrases_source_id: row.get(4)?,
                    talks_source_id: row.get(5)?,
                    profile_page_id: row.get(6)?,
                    last_synced_at_ms: row.get(7)?,
                    last_error: row.get(8)?,
                })
            },
        )
        .optional()
}

impl ExportStore for SessionExportStore {
    fn installation_id(&self) -> Result<String, NotionError> {
        self.run(|connection| {
            connection.query_row(
                "SELECT installation_id FROM installation WHERE id = 1",
                [],
                |row| row.get(0),
            )
        })
    }

    fn connection(&self) -> Result<Option<NotionConnection>, NotionError> {
        self.run(|connection| read_connection(connection))
    }

    fn save_connection(&self, value: &NotionConnection) -> Result<(), NotionError> {
        self.run(|connection| {
            connection.execute(
                "INSERT OR REPLACE INTO notion_connection (id, folder_page_id, folder_title,
                    workspace_name, mistakes_source_id, phrases_source_id, talks_source_id,
                    profile_page_id, last_synced_at, last_error)
                 VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                params![
                    value.folder_page_id,
                    value.folder_title,
                    value.workspace_name,
                    value.mistakes_source_id,
                    value.phrases_source_id,
                    value.talks_source_id,
                    value.profile_page_id,
                    value.last_synced_at_ms,
                    value.last_error
                ],
            )?;
            Ok(())
        })
    }

    fn clear(&self) -> Result<(), NotionError> {
        self.run(|connection| {
            connection.execute_batch("DELETE FROM notion_connection; DELETE FROM notion_rows;")
        })
    }

    fn snapshot(&self) -> Result<(ExportData, ProfileSummary), NotionError> {
        self.run(|connection| {
            let data = ExportData {
                talks: read_talks(connection)?,
                mistakes: read_mistakes(connection)?,
                phrases: read_phrases(connection)?,
            };
            let profile = read_profile(connection, &data)?;
            Ok((data, profile))
        })
    }

    fn sent_row(&self, kind: &str, key: &str) -> Result<Option<SentRow>, NotionError> {
        self.run(|connection| {
            connection
                .query_row(
                    "SELECT page_id, fingerprint FROM notion_rows WHERE kind = ?1 AND key = ?2",
                    params![kind, key],
                    |row| {
                        Ok(SentRow {
                            page_id: row.get(0)?,
                            fingerprint: row.get(1)?,
                        })
                    },
                )
                .optional()
        })
    }

    fn save_row(&self, kind: &str, key: &str, row: &SentRow) -> Result<(), NotionError> {
        self.run(|connection| {
            connection.execute(
                "INSERT OR REPLACE INTO notion_rows (kind, key, page_id, fingerprint)
                 VALUES (?1, ?2, ?3, ?4)",
                params![kind, key, row.page_id, row.fingerprint],
            )?;
            Ok(())
        })
    }

    fn forget_row(&self, kind: &str, key: &str) -> Result<(), NotionError> {
        self.run(|connection| {
            connection.execute(
                "DELETE FROM notion_rows WHERE kind = ?1 AND key = ?2",
                params![kind, key],
            )?;
            Ok(())
        })
    }

    fn forget_kind(&self, kind: &str) -> Result<(), NotionError> {
        self.run(|connection| {
            connection.execute("DELETE FROM notion_rows WHERE kind = ?1", [kind])?;
            Ok(())
        })
    }
}

#[cfg(test)]
#[path = "session_store_tests.rs"]
mod tests;
