use crate::{Status, sys};
use std::cell::RefCell;
use std::convert::Infallible;
use std::error::Error as StdError;
use std::fmt;
use sys::ArgumentRangeError;

thread_local! {
    /// Most recent NVAPI status failure on this thread, preformatted via
    /// [`NvapiError`]'s Display. Every failed call funnels through
    /// [`status_result`], so wrapper layers that swallow the error into
    /// `Option::None` (rendered as "supported: no") still leave the
    /// ORIGINAL status here for the CLI renderers to surface.
    static LAST_STATUS_ERROR: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Record a status failure (called from [`status_result`]).
fn record_status_error(err: &NvapiError) {
    LAST_STATUS_ERROR.with(|slot| *slot.borrow_mut() = Some(err.to_string()));
}

/// The most recent NVAPI status failure on this thread, if any.
pub fn last_status_error() -> Option<String> {
    LAST_STATUS_ERROR.with(|slot| slot.borrow().clone())
}

/// Forget the recorded failure — call at the start of each top-level
/// command so any annotation describes the current run only.
pub fn clear_status_error() {
    LAST_STATUS_ERROR.with(|slot| *slot.borrow_mut() = None);
}

pub fn status_result(nvid: sys::Api, status: sys::NvAPI_Status) -> Result<(), NvapiError> {
    match sys::Status::from_raw(status) {
        Ok(sys::Status::Ok) => Ok(()),
        Ok(status) => {
            let err = NvapiError::new(nvid, status);
            record_status_error(&err);
            Err(err)
        }
        // the driver returned a code outside the known table (newer driver or
        // NDA surface) — keep the raw code instead of collapsing it to
        // `Status::Error` where it is lost forever
        Err(_) => {
            let err = NvapiError {
                nvid,
                status: sys::Status::Error,
                raw_status: Some(status),
            };
            record_status_error(&err);
            Err(err)
        }
    }
}

#[derive(Debug)]
pub enum Error {
    Nvapi(NvapiError),
    ArgumentRange(ArgumentRangeError),
    /// A write path whose SET call succeeded (driver status 0) but whose
    /// mandatory readback verification found a different value retained —
    /// the driver accepted the write and silently dropped it. Carries the
    /// requested vs retained raw values so callers see the real mismatch
    /// instead of an out-of-range placeholder.
    RetainMismatch {
        what: &'static str,
        wrote: i32,
        retained: i32,
    },
    /// A readback verification could not locate the expected entry/field in
    /// the driver's response at all.
    VerifyMissing(&'static str),
    /// A write failed readback verification (or the SET returned an error
    /// after possibly consuming part of the buffer) and the restoration SET
    /// itself failed. Carries the restore error so callers can see that the
    /// GPU may be left partially modified instead of a swallowed `let _ =`.
    RollbackFailed(Box<Error>),
    /// A VBIOS image returned by the driver failed structural validation
    /// (legacy/PCIR/NPDS chain, PCI identity or additive checksums). The
    /// string carries the concrete failure so callers can refuse to write or
    /// patch a truncated image instead of receiving bare bytes.
    InvalidVbiosImage(String),
    /// An undocumented API path is refused by an architecture safety gate
    /// before any FFI call is issued (e.g. FreqsEnum on GB10/Hopper/unknown).
    UnsafeArchitecture(String),
}

impl Error {
    pub fn nvapi_status(&self) -> Option<Status> {
        match self {
            Error::Nvapi(e) => Some(e.status),
            Error::RollbackFailed(e) => e.nvapi_status(),
            _ => None,
        }
    }
}

#[derive(Debug)]
pub struct NvapiError {
    pub nvid: sys::Api,
    pub status: Status,
    /// The raw driver status code, set only when it has no known `Status`
    /// mapping (`status` is then `Status::Error`). Recognized statuses
    /// carry `None`.
    pub raw_status: Option<sys::NvAPI_Status>,
}

impl NvapiError {
    pub fn new(nvid: sys::Api, status: Status) -> Self {
        Self {
            nvid,
            status,
            raw_status: None,
        }
    }
}

impl StdError for NvapiError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(&self.status as _)
    }
}

impl fmt::Display for NvapiError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{:?} failed: {}", self.nvid, self.status)?;
        match self.raw_status {
            // status carries no numeric value — append the raw code verbatim
            Some(raw) => write!(f, " (raw status {} / {:#x})", raw, raw)?,
            // known status: annotate the numeric code so log lines and the
            // CLI carry the same information as `get-pmgr-arbiter`-style
            // structured output (e.g. "NVAPI_NOT_SUPPORTED (-104)")
            None => write!(f, " ({})", self.status.raw())?,
        }
        // Library-load failures fold their OS-level reason into a bare
        // NVAPI_LIBRARY_NOT_FOUND at the FFI boundary; the sys loader
        // records the real GetLastError/dlerror detail — append it here so
        // no consumer ever sees just "cannot be loaded".
        if matches!(self.status, Status::LibraryNotFound) {
            if let Some(err) = sys::nvapi::last_load_error() {
                write!(f, ": {err}")?;
            }
        }
        Ok(())
    }
}

impl From<Infallible> for NvapiError {
    fn from(e: Infallible) -> Self {
        match e {}
    }
}

impl From<Infallible> for Error {
    fn from(e: Infallible) -> Self {
        match e {}
    }
}

impl From<NvapiError> for Error {
    fn from(e: NvapiError) -> Self {
        Error::Nvapi(e)
    }
}

impl From<ArgumentRangeError> for Error {
    fn from(e: ArgumentRangeError) -> Self {
        Error::ArgumentRange(e)
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Error::Nvapi(e) => Some(e as _),
            Error::ArgumentRange(e) => Some(e as _),
            Error::RollbackFailed(e) => Some(&**e as _),
            // self-descriptive: the requested/retained values are already in
            // the Display output, no underlying status to chain
            Error::RetainMismatch { .. }
            | Error::VerifyMissing(_)
            | Error::InvalidVbiosImage(_)
            | Error::UnsafeArchitecture(_) => None,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Error::Nvapi(e) => fmt::Display::fmt(e, f),
            Error::ArgumentRange(e) => fmt::Display::fmt(e, f),
            Error::RetainMismatch {
                what,
                wrote,
                retained,
            } => write!(
                f,
                "driver did not retain requested value ({what}): wrote {wrote}, read back {retained}"
            ),
            Error::VerifyMissing(what) => write!(f, "verification readback missing {what}"),
            Error::RollbackFailed(e) => write!(f, "rollback failed after write verification: {e}"),
            Error::InvalidVbiosImage(msg) => write!(f, "invalid VBIOS image: {msg}"),
            Error::UnsafeArchitecture(msg) => write!(f, "unsafe architecture gate: {msg}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retain_mismatch_display_carries_values() {
        let err = Error::RetainMismatch {
            what: "volt-rail control payload slot",
            wrote: 2000,
            retained: 0,
        };
        assert_eq!(
            err.to_string(),
            "driver did not retain requested value (volt-rail control payload slot): wrote 2000, read back 0"
        );
        assert_eq!(
            Error::VerifyMissing("control entry").to_string(),
            "verification readback missing control entry"
        );
    }
}
