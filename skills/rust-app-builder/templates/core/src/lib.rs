use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

uniffi::setup_scaffolding!();

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Summary {
    pub words: u64,
    pub longest: String,
}

#[derive(Debug, thiserror::Error, uniffi::Error)]
#[uniffi(flat_error)]
pub enum CoreError {
    #[error("{0}")]
    InvalidInput(String),
    #[error("cancelled")]
    Cancelled,
}

#[derive(Default, uniffi::Object)]
pub struct Engine {
    cancelled: AtomicBool,
}

#[uniffi::export]
impl Engine {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn summarise(&self, text: String) -> Result<Summary, CoreError> {
        let mut words = 0;
        let mut longest = "";
        for word in text.split_whitespace() {
            if self.cancelled.load(Ordering::Acquire) {
                return Err(CoreError::Cancelled);
            }
            words += 1;
            if word.chars().count() > longest.chars().count() {
                longest = word;
            }
        }
        if words == 0 {
            return Err(CoreError::InvalidInput("text is empty".into()));
        }
        Ok(Summary {
            words,
            longest: longest.to_owned(),
        })
    }

    /// Must never panic: a panic here is fatal in Swift.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_words_and_finds_longest() {
        let got = Engine::new().summarise("one three five".into()).unwrap();
        assert_eq!(
            got,
            Summary {
                words: 3,
                longest: "three".into()
            }
        );
    }

    #[test]
    fn empty_text_is_rejected() {
        assert!(matches!(
            Engine::new().summarise(" ".into()),
            Err(CoreError::InvalidInput(_))
        ));
    }

    #[test]
    fn cancel_stops_work() {
        let engine = Engine::new();
        engine.cancel();
        assert!(matches!(
            engine.summarise("a b".into()),
            Err(CoreError::Cancelled)
        ));
    }
}
