use super::errors::{
    EnforcedLimitsError,
    FuncError,
    GlobalError,
    InstantiationError,
    IrError,
    LinkerError,
};
use crate::{
    TrapCode,
    engine::{ResumableHostTrapError, ResumableOutOfFuelError, TranslationError},
    limits::LimitsError,
    module::ReadError,
};
use alloc::{boxed::Box, string::String};
use core::{
    fmt,
    fmt::{Debug, Display},
    mem::ManuallyDrop,
    ptr::{self, NonNull},
};
use wasmi_core::{FuelError, HostError, MemoryError, TableError};
use wasmparser::BinaryReaderError as WasmError;

#[cfg(feature = "wat")]
use wat::Error as WatError;

/// The generic Wasmi root error type.
pub struct Error {
    /// The underlying kind of the error and its specific information.
    ///
    /// # Note
    ///
    /// Points to a static error kind for traps and translation allocation failures.
    /// All other kinds are stored in an owned `Box<ErrorKind>`.
    kind: NonNull<ErrorKind>,
}

// SAFETY: `Error` is either a `Box<ErrorKind>` or a `&'static ErrorKind`, both are `Send + Sync`.
unsafe impl Send for Error {}
// SAFETY: `Error` is either a `Box<ErrorKind>` or a `&'static ErrorKind`, both are `Send + Sync`.
unsafe impl Sync for Error {}

// Compile-test to make sure that `ErrorKind` is `Send` + `Sync`.
const _: () = {
    const fn f<T: Send + Sync>() {}
    f::<ErrorKind>()
};

/// Returns the unique `static` [`ErrorKind`] for `code`.
fn static_trap_kind(code: TrapCode) -> &'static ErrorKind {
    macro_rules! static_trap_kinds {
        ( $( $(#[$attr:meta])* $name:ident = $discr:literal ),* $(,)? ) => {
            match code {
                $(
                    TrapCode::$name => {
                        static KIND: ErrorKind = ErrorKind::TrapCode(TrapCode::$name);
                        &KIND
                    }
                )*
                _ => unreachable!("`for_each_trap_code!` covers all trap codes"),
            }
        };
    }
    wasmi_core::for_each_trap_code!(static_trap_kinds)
}

/// The error kind for a translation allocation failure.
static TRANSLATION_OUT_OF_MEMORY: ErrorKind =
    ErrorKind::Translation(TranslationError::OutOfSystemMemory);

impl Drop for Error {
    fn drop(&mut self) {
        if self.is_static() {
            return;
        }
        // SAFETY: non-`static` `kind`s are owned and originate from `Box::into_raw`.
        drop(unsafe { Box::from_raw(self.kind.as_ptr()) })
    }
}

impl Debug for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Error").field("kind", self.kind()).finish()
    }
}

#[test]
fn error_size() {
    use core::mem;
    assert_eq!(mem::size_of::<Error>(), 8);
}

#[test]
fn trap_code_errors_do_not_allocate() {
    for code in (0..=u8::MAX).filter_map(|code| TrapCode::try_from(code).ok()) {
        let mut error = Error::from(code);
        assert!(ptr::eq(error.kind(), Error::from(code).kind()));
        assert_eq!(error.as_trap_code(), Some(code));
        assert!(error.downcast_mut::<HostErrorStub>().is_none());
        assert!(error.downcast::<HostErrorStub>().is_none());
    }
}

#[test]
fn translation_out_of_memory_does_not_allocate() {
    let mut error = Error::from(TranslationError::OutOfSystemMemory);
    assert!(ptr::eq(error.kind(), &TRANSLATION_OUT_OF_MEMORY));
    assert!(error.downcast_mut::<HostErrorStub>().is_none());
    assert!(error.downcast::<HostErrorStub>().is_none());
}

#[test]
fn host_errors_downcast() {
    let mut error = Error::host(HostErrorStub(42));
    assert_eq!(error.downcast_ref::<HostErrorStub>().map(|e| e.0), Some(42));
    error.downcast_mut::<HostErrorStub>().unwrap().0 = 7;
    assert_eq!(error.downcast::<HostErrorStub>().map(|e| e.0), Some(7));
    drop(Error::host(HostErrorStub(42)));
}

#[cfg(test)]
#[derive(Debug)]
struct HostErrorStub(i32);

#[cfg(test)]
impl HostError for HostErrorStub {}

#[cfg(test)]
impl Display for HostErrorStub {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "HostErrorStub({})", self.0)
    }
}

impl Error {
    /// Creates a new [`Error`] from the [`ErrorKind`].
    ///
    /// Traps and translation allocation failures use static error kinds.
    fn from_kind(kind: ErrorKind) -> Self {
        let kind = match kind {
            ErrorKind::TrapCode(code) => NonNull::from(static_trap_kind(code)),
            ErrorKind::Translation(TranslationError::OutOfSystemMemory) => {
                NonNull::from(&TRANSLATION_OUT_OF_MEMORY)
            }
            // SAFETY: `Box::into_raw` never returns a null pointer.
            kind => unsafe { NonNull::new_unchecked(Box::into_raw(Box::new(kind))) },
        };
        Self { kind }
    }

    /// Returns `true` if `self.kind` points to a static error kind.
    fn is_static(&self) -> bool {
        match self.kind() {
            ErrorKind::TrapCode(code) => {
                debug_assert!(ptr::eq(self.kind(), static_trap_kind(*code)));
                true
            }
            ErrorKind::Translation(TranslationError::OutOfSystemMemory) => {
                debug_assert!(ptr::eq(self.kind(), &TRANSLATION_OUT_OF_MEMORY));
                true
            }
            _ => false,
        }
    }

    /// Returns an exclusive reference to the owned [`ErrorKind`] if `self` is not `static`.
    fn kind_mut(&mut self) -> Option<&mut ErrorKind> {
        if self.is_static() {
            return None;
        }
        // SAFETY: non-`static` `kind`s are owned by `self` and originate from `Box::into_raw`.
        Some(unsafe { self.kind.as_mut() })
    }

    /// Returns the owned [`ErrorKind`] if `self` is not `static`.
    fn into_boxed(self) -> Option<Box<ErrorKind>> {
        if self.is_static() {
            return None;
        }
        let this = ManuallyDrop::new(self);
        // SAFETY: non-`static` `kind`s are owned by `self` and originate from `Box::into_raw`.
        Some(unsafe { Box::from_raw(this.kind.as_ptr()) })
    }

    /// Creates a new [`Error`] described by a `message`.
    #[inline]
    #[cold]
    pub fn new<T>(message: T) -> Self
    where
        T: Into<String>,
    {
        Self::from_kind(ErrorKind::Message(message.into().into_boxed_str()))
    }

    /// Creates a custom [`HostError`].
    #[inline]
    #[cold]
    pub fn host<E>(host_error: E) -> Self
    where
        E: HostError,
    {
        Self::from_kind(ErrorKind::Host(Box::new(host_error)))
    }

    /// Creates a new `Error` representing an explicit program exit with a classic `i32` exit status value.
    ///
    /// # Note
    ///
    /// This is usually used as return code by WASI applications.
    #[inline]
    #[cold]
    pub fn i32_exit(status: i32) -> Self {
        Self::from_kind(ErrorKind::I32ExitStatus(status))
    }

    /// Returns the [`ErrorKind`] of the [`Error`].
    pub fn kind(&self) -> &ErrorKind {
        // SAFETY: `kind` either is a `&'static ErrorKind` or is owned by `self`.
        unsafe { self.kind.as_ref() }
    }

    /// Returns a reference to [`TrapCode`] if [`Error`] is a [`TrapCode`].
    pub fn as_trap_code(&self) -> Option<TrapCode> {
        self.kind().as_trap_code()
    }

    /// Returns the classic `i32` exit program code of a `Trap` if any.
    ///
    /// Otherwise returns `None`.
    pub fn i32_exit_status(&self) -> Option<i32> {
        self.kind().as_i32_exit_status()
    }

    /// Downcasts the [`Error`] into the `T: HostError` if possible.
    ///
    /// Returns `None` otherwise.
    #[inline]
    pub fn downcast_ref<T>(&self) -> Option<&T>
    where
        T: HostError,
    {
        self.kind()
            .as_host()
            .and_then(<dyn HostError + 'static>::downcast_ref)
    }

    /// Downcasts the [`Error`] into the `T: HostError` if possible.
    ///
    /// Returns `None` otherwise.
    #[inline]
    pub fn downcast_mut<T>(&mut self) -> Option<&mut T>
    where
        T: HostError,
    {
        self.kind_mut()?
            .as_host_mut()
            .and_then(<dyn HostError + 'static>::downcast_mut)
    }

    /// Consumes `self` to downcast the [`Error`] into the `T: HostError` if possible.
    ///
    /// Returns `None` otherwise.
    #[inline]
    pub fn downcast<T>(self) -> Option<T>
    where
        T: HostError,
    {
        self.into_boxed()?
            .into_host()
            .and_then(|error| error.downcast().ok())
            .map(|boxed| *boxed)
    }

    /// Returns `true` if the [`Error`] represents an out-of-fuel error.
    #[expect(unused)] // TODO: resolve unused API - used in resumable function calling
    pub(crate) fn is_out_of_fuel(&self) -> bool {
        matches!(
            self.kind(),
            ErrorKind::TrapCode(TrapCode::OutOfFuel)
                | ErrorKind::ResumableOutOfFuel(_)
                | ErrorKind::Memory(MemoryError::OutOfFuel { .. })
                | ErrorKind::Table(TableError::OutOfFuel { .. })
                | ErrorKind::Fuel(FuelError::OutOfFuel { .. })
        )
    }
}

impl core::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        Display::fmt(self.kind(), f)
    }
}

/// An error that may occur upon operating on Wasm modules or module instances.
#[derive(Debug)]
#[non_exhaustive]
pub enum ErrorKind {
    /// A trap code as defined by the WebAssembly specification.
    TrapCode(TrapCode),
    /// A message usually provided by Wasmi users of host function calls.
    Message(Box<str>),
    /// An `i32` exit status usually used by WASI applications.
    I32ExitStatus(i32),
    /// A trap as defined by the WebAssembly specification.
    Host(Box<dyn HostError>),
    /// An error returned from a resumable call when a host function traps.
    ///
    /// # Note
    ///
    /// This error kind is meant for internal uses only in order to resume a call
    /// after a host function trapped. This should never actually reach user code
    /// thus we hide its documentation.
    #[doc(hidden)]
    ResumableHostTrap(ResumableHostTrapError),
    /// An error returned by a resumable call when running out of fuel.
    ///
    /// # Note
    ///
    /// This error kind is meant for internal uses only in order to resume a call
    /// after a running out of fuel. This should never actually reach user code
    /// thus we hide its documentation.
    #[doc(hidden)]
    ResumableOutOfFuel(ResumableOutOfFuelError),
    /// A global variable error.
    Global(GlobalError),
    /// A linear memory error.
    Memory(MemoryError),
    /// A table error.
    Table(TableError),
    /// A linker error.
    Linker(LinkerError),
    /// A module instantiation error.
    Instantiation(InstantiationError),
    /// A fuel error.
    Fuel(FuelError),
    /// A function error.
    Func(FuncError),
    /// Encountered when there is a problem with the Wasm input stream.
    Read(ReadError),
    /// Encountered when there is a Wasm parsing or validation error.
    Wasm(WasmError),
    /// Encountered when there is a Wasm to Wasmi translation error.
    Translation(TranslationError),
    /// Encountered when an enforced limit is exceeded.
    UserLimits(EnforcedLimitsError),
    /// Encountered when a Wasmi implementation limit is exceeded.
    ImplementationLimits(LimitsError),
    /// Encountered for Wasmi bytecode related errors.
    Ir(IrError),
    /// Encountered an error from the `wat` crate.
    #[cfg(feature = "wat")]
    Wat(WatError),
}

impl ErrorKind {
    /// Returns a reference to [`TrapCode`] if [`ErrorKind`] is a [`TrapCode`].
    pub fn as_trap_code(&self) -> Option<TrapCode> {
        let trap_code = match self {
            | Self::TrapCode(trap_code) => *trap_code,
            | Self::ResumableOutOfFuel(_)
            | Self::Fuel(FuelError::OutOfFuel { .. })
            | Self::Table(TableError::OutOfFuel { .. })
            | Self::Memory(MemoryError::OutOfFuel { .. }) => TrapCode::OutOfFuel,
            | Self::Memory(MemoryError::OutOfBoundsAccess)
            | Self::Memory(MemoryError::OutOfBoundsGrowth) => TrapCode::MemoryOutOfBounds,
            | Self::Table(TableError::ElementTypeMismatch) => TrapCode::BadSignature,
            | Self::Table(TableError::SetOutOfBounds)
            | Self::Table(TableError::FillOutOfBounds)
            | Self::Table(TableError::GrowOutOfBounds)
            | Self::Table(TableError::InitOutOfBounds) => TrapCode::TableOutOfBounds,
            _ => return None,
        };
        Some(trap_code)
    }

    /// Returns a [`i32`] if [`ErrorKind`] is an [`ErrorKind::I32ExitStatus`].
    pub fn as_i32_exit_status(&self) -> Option<i32> {
        match self {
            Self::I32ExitStatus(exit_status) => Some(*exit_status),
            _ => None,
        }
    }

    /// Returns a dynamic reference to [`HostError`] if [`ErrorKind`] is a [`HostError`].
    pub fn as_host(&self) -> Option<&dyn HostError> {
        match self {
            Self::Host(error) => Some(error.as_ref()),
            _ => None,
        }
    }

    /// Returns a dynamic reference to [`HostError`] if [`ErrorKind`] is a [`HostError`].
    pub fn as_host_mut(&mut self) -> Option<&mut dyn HostError> {
        match self {
            Self::Host(error) => Some(error.as_mut()),
            _ => None,
        }
    }

    /// Returns the [`HostError`] if [`ErrorKind`] is a [`HostError`].
    pub fn into_host(self) -> Option<Box<dyn HostError>> {
        match self {
            Self::Host(error) => Some(error),
            _ => None,
        }
    }
}

impl core::error::Error for ErrorKind {}

impl Display for ErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::TrapCode(error) => Display::fmt(error, f),
            Self::I32ExitStatus(status) => write!(f, "Exited with i32 exit status {status}"),
            Self::Message(message) => Display::fmt(message, f),
            Self::Host(error) => Display::fmt(error, f),
            Self::Global(error) => Display::fmt(error, f),
            Self::Memory(error) => Display::fmt(error, f),
            Self::Table(error) => Display::fmt(error, f),
            Self::Linker(error) => Display::fmt(error, f),
            Self::Func(error) => Display::fmt(error, f),
            Self::Instantiation(error) => Display::fmt(error, f),
            Self::Fuel(error) => Display::fmt(error, f),
            Self::Read(error) => Display::fmt(error, f),
            Self::Wasm(error) => Display::fmt(error, f),
            Self::Translation(error) => Display::fmt(error, f),
            Self::UserLimits(error) => Display::fmt(error, f),
            Self::ImplementationLimits(error) => Display::fmt(error, f),
            Self::ResumableHostTrap(error) => Display::fmt(error, f),
            Self::ResumableOutOfFuel(error) => Display::fmt(error, f),
            Self::Ir(error) => Display::fmt(error, f),
            #[cfg(feature = "wat")]
            Self::Wat(error) => Display::fmt(error, f),
        }
    }
}

macro_rules! impl_from {
    ( $( impl From<$from:ident> for Error::$name:ident );* $(;)? ) => {
        $(
            impl From<$from> for Error {
                #[inline]
                #[cold]
                fn from(error: $from) -> Self {
                    Self::from_kind(ErrorKind::$name(error))
                }
            }
        )*
    }
}
impl_from! {
    impl From<TrapCode> for Error::TrapCode;
    impl From<GlobalError> for Error::Global;
    impl From<MemoryError> for Error::Memory;
    impl From<TableError> for Error::Table;
    impl From<LinkerError> for Error::Linker;
    impl From<InstantiationError> for Error::Instantiation;
    impl From<TranslationError> for Error::Translation;
    impl From<WasmError> for Error::Wasm;
    impl From<ReadError> for Error::Read;
    impl From<FuelError> for Error::Fuel;
    impl From<FuncError> for Error::Func;
    impl From<EnforcedLimitsError> for Error::UserLimits;
    impl From<LimitsError> for Error::ImplementationLimits;
    impl From<ResumableHostTrapError> for Error::ResumableHostTrap;
    impl From<ResumableOutOfFuelError> for Error::ResumableOutOfFuel;
    impl From<IrError> for Error::Ir;
}
#[cfg(feature = "wat")]
impl_from! {
    impl From<WatError> for Error::Wat;
}
