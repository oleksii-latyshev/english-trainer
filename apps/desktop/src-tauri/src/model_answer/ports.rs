use super::{
    domain::{AnswerPhrase, StoredAnswer, WriteFailure},
    error::ModelAnswerError,
};

pub trait ModelAnswerStore: Send + Sync {
    fn today(&self) -> Result<String, ModelAnswerError>;
    fn load(&self, day: &str) -> Result<Option<StoredAnswer>, ModelAnswerError>;
    fn save(&self, answer: &StoredAnswer) -> Result<(), ModelAnswerError>;
}

pub trait PhraseSource: Send + Sync {
    fn phrases(&self) -> Result<Vec<AnswerPhrase>, ModelAnswerError>;
}

pub trait ModelAnswerWriter: Send + Sync {
    fn write(&self, question: &str, phrases: &[AnswerPhrase]) -> Result<Vec<String>, WriteFailure>;
}
