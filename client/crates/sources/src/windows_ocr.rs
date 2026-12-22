//! Card titles read by the Windows OCR engine (`Windows.Media.Ocr`), in process: ~3 ms a title,
//! nothing to install beyond a Windows language pack.

use std::{
    sync::{Arc, Condvar, Mutex, PoisonError},
    time::{Duration, Instant},
};

use riemann_core::source::{SourceError, TitleReader};
use riemann_vision::{Gray, Title, ocr_input};
use windows::{
    Foundation::{AsyncStatus, IAsyncOperation},
    Globalization::Language,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::{OcrEngine, OcrResult},
    Security::Cryptography::CryptographicBuffer,
    core::HSTRING,
};

/// A read never blocks an analysis worker longer than this, waiting for its turn included.
const READ_TIMEOUT: Duration = Duration::from_millis(1500);
/// The first read loads the recognizer model, slower when the game is loading from the same disk.
const WARM_TIMEOUT: Duration = Duration::from_secs(5);
/// Titles are a few words; anything longer is noise and is cut.
const MAX_TITLE_CHARS: usize = 160;

#[derive(Debug, thiserror::Error)]
pub enum OcrInitError {
    #[error("{0} is not a BCP-47 language tag")]
    InvalidLanguage(String),
    #[error("no Windows OCR language pack for {0}")]
    MissingLanguage(String),
    #[error("the Windows OCR warm-up read failed: {0}")]
    Warm(#[from] OcrError),
    #[error("Windows OCR: {0}")]
    Engine(#[from] windows::core::Error),
}

#[derive(Debug, thiserror::Error)]
pub enum OcrError {
    #[error("image of {width}x{height} is outside what the engine reads")]
    Size { width: usize, height: usize },
    #[error("Windows OCR timed out")]
    Timeout,
    #[error("Windows OCR is still busy with an earlier read")]
    Busy,
    #[error("Windows OCR dropped a read without answering")]
    Abandoned,
    #[error("Windows OCR: {0}")]
    Engine(#[from] windows::core::Error),
}

impl From<OcrError> for SourceError {
    fn from(error: OcrError) -> Self {
        match error {
            OcrError::Busy | OcrError::Abandoned | OcrError::Engine(_) => Self::Unavailable(error.to_string()),
            OcrError::Size { .. } => Self::Invalid(error.to_string()),
            OcrError::Timeout => Self::Timeout,
        }
    }
}

impl From<OcrInitError> for SourceError {
    fn from(error: OcrInitError) -> Self {
        match error {
            OcrInitError::InvalidLanguage(_) => Self::Invalid(error.to_string()),
            OcrInitError::MissingLanguage(_) | OcrInitError::Warm(_) | OcrInitError::Engine(_) => {
                Self::Unavailable(error.to_string())
            }
        }
    }
}

/// `TryCreate*` answers "no engine" with a null object, which windows-rs reports as an error
/// carrying a success code; any failure code is a real fault.
fn missing_or_fault(error: windows::core::Error, tag: &str) -> OcrInitError {
    if error.code().is_ok() { OcrInitError::MissingLanguage(tag.to_owned()) } else { OcrInitError::Engine(error) }
}

/// Whether the engine is reading, and the signal that it stopped.
type Reading = Arc<(Mutex<bool>, Condvar)>;

/// One read at a time: an engine refuses a second `RecognizeAsync` while one runs
/// (0x80004004, "Another RecognizeAsync operation is already running"), and a read that timed
/// out still runs in Windows until it finishes.
#[derive(Debug, Default)]
struct Turn(Reading);

/// The engine's turn, given back when dropped.
#[derive(Debug)]
struct Held(Reading);

impl Turn {
    /// The turn, if it is free before `deadline`; a turn freed too late for a read is passed on.
    fn take(&self, deadline: Instant) -> Result<Held, OcrError> {
        let (busy, freed) = &*self.0;
        let busy = busy.lock().unwrap_or_else(PoisonError::into_inner);
        let wait = deadline.saturating_duration_since(Instant::now());
        let (mut busy, _) = freed.wait_timeout_while(busy, wait, |busy| *busy).unwrap_or_else(PoisonError::into_inner);
        if *busy {
            return Err(OcrError::Busy);
        }
        if Instant::now() >= deadline {
            freed.notify_one();
            return Err(OcrError::Busy);
        }
        *busy = true;
        Ok(Held(Arc::clone(&self.0)))
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        let (busy, freed) = &*self.0;
        *busy.lock().unwrap_or_else(PoisonError::into_inner) = false;
        freed.notify_one();
    }
}

/// One read in flight. The reader and Windows' completion callback share it, so the turn is
/// given back only once both are done with it: the reader after cancelling a read it gave up on,
/// the callback once Windows answers or drops it.
#[derive(Debug)]
struct Pending {
    answer: Mutex<Option<Result<OcrResult, OcrError>>>,
    answered: Condvar,
    _turn: Held,
}

impl Pending {
    fn answer(&self, read: Result<OcrResult, OcrError>) {
        let mut answer = self.answer.lock().unwrap_or_else(PoisonError::into_inner);
        if answer.is_none() {
            *answer = Some(read);
        }
        self.answered.notify_one();
    }

    /// Windows' answer, or `None` when `deadline` passes first.
    fn wait(&self, deadline: Instant) -> Option<Result<OcrResult, OcrError>> {
        let answer = self.answer.lock().unwrap_or_else(PoisonError::into_inner);
        let wait = deadline.saturating_duration_since(Instant::now());
        let (mut answer, _) = self
            .answered
            .wait_timeout_while(answer, wait, |read| read.is_none())
            .unwrap_or_else(PoisonError::into_inner);
        answer.take()
    }
}

/// The callback's side: a read Windows drops without calling back is answered as abandoned.
struct Answerer(Arc<Pending>);

impl Drop for Answerer {
    fn drop(&mut self) {
        self.0.answer(Err(OcrError::Abandoned));
    }
}

#[derive(Debug)]
pub struct WindowsOcr {
    engine: OcrEngine,
    /// The BCP-47 tag the engine reads.
    language: String,
    /// The language asked for has no pack: another one reads.
    fallback: bool,
    max_dimension: u32,
    turn: Turn,
}

impl WindowsOcr {
    /// An engine for a BCP-47 tag (`pt-BR`, `en-US`). Fails when its language pack is missing.
    pub fn new(tag: &str) -> Result<Self, OcrInitError> {
        let htag = HSTRING::from(tag);
        if !Language::IsWellFormed(&htag)? {
            return Err(OcrInitError::InvalidLanguage(tag.to_owned()));
        }
        let language = Language::CreateLanguage(&htag)?;
        let engine = OcrEngine::TryCreateFromLanguage(&language).map_err(|e| missing_or_fault(e, tag))?;
        Self::warm(engine, false)
    }

    /// The engine for `tag`, or else for the user's Windows profile languages, or else any
    /// installed recognizer, so a missing pack costs accuracy on accents instead of disabling
    /// the overlay. `fallback()` tells the player a pack is missing.
    pub fn with_fallback(tag: &str) -> Result<Self, OcrInitError> {
        match Self::new(tag) {
            Err(OcrInitError::MissingLanguage(_)) => {
                let engine = match OcrEngine::TryCreateFromUserProfileLanguages() {
                    Ok(engine) => engine,
                    Err(error) => any_installed(error, tag)?,
                };
                Self::warm(engine, true)
            }
            other => other,
        }
    }

    /// Windows loads the recognizer model on the first read (~35 ms, more on a cold disk): one
    /// read of a few strokes at startup keeps that off the first offer.
    fn warm(engine: OcrEngine, fallback: bool) -> Result<Self, OcrInitError> {
        let language = engine.RecognizerLanguage()?.LanguageTag()?.to_string_lossy();
        let max_dimension = OcrEngine::MaxImageDimension()?;
        let reader = Self { engine, language, fallback, max_dimension, turn: Turn::default() };
        reader.read_within(&strokes(), WARM_TIMEOUT)?;
        Ok(reader)
    }

    pub fn language(&self) -> &str {
        &self.language
    }

    pub fn fallback(&self) -> bool {
        self.fallback
    }

    /// Words joined by single spaces, cut at `MAX_TITLE_CHARS`.
    pub fn read(&self, image: &Gray) -> Result<String, OcrError> {
        self.read_within(image, READ_TIMEOUT)
    }

    fn read_within(&self, image: &Gray, timeout: Duration) -> Result<String, OcrError> {
        let size_error = || OcrError::Size { width: image.width(), height: image.height() };
        let side = |n: usize| {
            u32::try_from(n).ok().filter(|n| (1..=self.max_dimension).contains(n)).and_then(|n| i32::try_from(n).ok())
        };
        let (Some(width), Some(height)) = (side(image.width()), side(image.height())) else {
            return Err(size_error());
        };
        let deadline = Instant::now() + timeout;
        let turn = self.turn.take(deadline)?;
        let buffer = CryptographicBuffer::CreateFromByteArray(image.pixels())?;
        let bitmap = SoftwareBitmap::CreateCopyFromBuffer(&buffer, BitmapPixelFormat::Gray8, width, height)?;
        let operation = self.engine.RecognizeAsync(&bitmap)?;
        let pending = Arc::new(Pending { answer: Mutex::new(None), answered: Condvar::new(), _turn: turn });
        let answerer = Answerer(Arc::clone(&pending));
        let read = match operation.when(move |read| answerer.0.answer(read.map_err(OcrError::from))) {
            Ok(()) => pending.wait(deadline),
            Err(error) => Some(Err(error.into())),
        };
        let read = match read {
            Some(Ok(read)) => read,
            Some(Err(error)) => {
                stop(&operation);
                return Err(error);
            }
            None => {
                stop(&operation);
                return Err(OcrError::Timeout);
            }
        };
        Ok(normalize_title(&read.Text()?.to_string_lossy()))
    }
}

/// Cancels a read still running. The read's own outcome is already decided; one that cannot be
/// cancelled keeps the turn until Windows finishes it, and the failure is logged.
fn stop(operation: &IAsyncOperation<OcrResult>) {
    if !operation.Status().is_ok_and(|status| status == AsyncStatus::Started) {
        return;
    }
    if let Err(error) = operation.Cancel() {
        log::warn!("OCR: a read past its time could not be cancelled: {error}");
    }
}

/// The first installed recognizer, when the profile languages have none.
fn any_installed(error: windows::core::Error, tag: &str) -> Result<OcrEngine, OcrInitError> {
    let missing = missing_or_fault(error, tag);
    if !matches!(missing, OcrInitError::MissingLanguage(_)) {
        return Err(missing);
    }
    OcrEngine::AvailableRecognizerLanguages()?
        .into_iter()
        .find_map(|language| OcrEngine::TryCreateFromLanguage(&language).ok())
        .ok_or(missing)
}

/// A few bright bars, as a title's letters reach the recognizer: real strokes, so the warm-up
/// read runs the whole recognizer rather than stopping at an empty image.
fn strokes() -> Gray {
    const WIDTH: usize = 24;
    const HEIGHT: usize = 8;
    let rgb = (0..WIDTH * HEIGHT)
        .flat_map(|at| {
            let lit = (at % WIDTH) % 4 < 2 && (1..HEIGHT - 1).contains(&(at / WIDTH));
            [if lit { u8::MAX } else { 0 }; 3]
        })
        .collect();
    ocr_input(&Title::new(WIDTH, HEIGHT, rgb).unwrap_or_else(|_| unreachable!("the bars fill the size")))
}

fn normalize_title(text: &str) -> String {
    let mut title = String::with_capacity(text.len().min(MAX_TITLE_CHARS));
    let mut chars = 0;
    for word in text.split_whitespace() {
        if !title.is_empty() {
            // A space with no room for a letter after it would end the title.
            if chars + 1 >= MAX_TITLE_CHARS {
                break;
            }
            title.push(' ');
            chars += 1;
        }
        for c in word.chars().take(MAX_TITLE_CHARS - chars) {
            title.push(c);
            chars += 1;
        }
    }
    title
}

impl TitleReader for WindowsOcr {
    fn read(&self, title: &Gray) -> Result<String, SourceError> {
        Self::read(self, title).map_err(SourceError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_lose_extra_whitespace_and_stop_at_the_limit_on_a_character() {
        assert_eq!(normalize_title(" Pão\r\n com\tQueijo  "), "Pão com Queijo");
        assert_eq!(normalize_title(&"ã".repeat(MAX_TITLE_CHARS + 5)).chars().count(), MAX_TITLE_CHARS);
        let full = format!("{} b", "a".repeat(MAX_TITLE_CHARS - 2));
        assert_eq!(normalize_title(&full).chars().count(), MAX_TITLE_CHARS, "the space counts");
        let cut_at_space = format!("{} b", "a".repeat(MAX_TITLE_CHARS));
        assert_eq!(normalize_title(&cut_at_space), "a".repeat(MAX_TITLE_CHARS));
    }

    #[test]
    fn a_read_waits_for_the_turn_and_gives_up_at_its_deadline() {
        let turn = Turn::default();
        let first = turn.take(Instant::now() + Duration::from_secs(1)).expect("free");
        assert!(matches!(turn.take(Instant::now() + Duration::from_millis(20)), Err(OcrError::Busy)));
        std::thread::scope(|scope| {
            let waiting = scope.spawn(|| turn.take(Instant::now() + Duration::from_secs(5)).map(drop));
            std::thread::sleep(Duration::from_millis(20));
            drop(first);
            waiting.join().expect("no panic").expect("handed over");
        });
        assert!(matches!(turn.take(Instant::now()), Err(OcrError::Busy)), "no time left for a read");
        turn.take(Instant::now() + Duration::from_secs(1)).expect("an expired deadline leaves the turn free");
    }
}
