use crate::RawRef;
use alloc::sync::Arc;
use core::{
    error::Error,
    fmt::{self, Debug},
};

/// Fuel costs of Wasm operations whose cost depends on their input size.
///
/// [`DefaultFuelCosts`] provides Wasmi's defaults.
///
/// # Note
///
/// - Only Wasm instructions and lazy compilation are charged. Host-side calls such as
///   `Memory::grow` or `Table::fill` are not.
/// - Implementations should saturate on overflow. A panic propagates out of the Wasm
///   call or compilation that charged the fuel.
pub trait FuelCosts {
    /// Fuel for `memory.grow` adding `len` bytes.
    fn memory_grow(&self, len: usize) -> u64;

    /// Fuel for `memory.copy` of `len` bytes.
    fn memory_copy(&self, len: usize) -> u64;

    /// Fuel for `memory.fill` of `len` bytes.
    fn memory_fill(&self, len: usize) -> u64;

    /// Fuel for `memory.init` of `len` bytes.
    fn memory_init(&self, len: usize) -> u64;

    /// Fuel for `table.grow` adding `len` elements.
    fn table_grow(&self, len: usize) -> u64;

    /// Fuel for `table.copy` of `len` elements.
    fn table_copy(&self, len: usize) -> u64;

    /// Fuel for `table.fill` of `len` elements.
    fn table_fill(&self, len: usize) -> u64;

    /// Fuel for `table.init` of `len` elements.
    fn table_init(&self, len: usize) -> u64;

    /// Fuel for translating a function body of `len` bytes to Wasmi IR.
    fn translate_func(&self, len: usize) -> u64;

    /// Fuel for validating a function body of `len` bytes.
    fn validate_func(&self, len: usize) -> u64;

    /// Fuel for zero-initializing `len` non-parameter locals, charged on every call.
    fn zero_locals(&self, len: usize) -> u64;
}

/// Wasmi's default [`FuelCosts`].
#[derive(Debug, Default, Copy, Clone)]
pub struct DefaultFuelCosts;

impl DefaultFuelCosts {
    /// Bytes copied per unit of fuel.
    ///
    /// This `memcpy` cost is the baseline that the other costs were benchmarked against.
    const BYTES_PER_FUEL: u64 = 64;

    /// Size of a table element in bytes.
    const BYTES_PER_REF: u64 = size_of::<RawRef>() as u64;

    /// Size of a local in bytes, i.e. one 8-byte cell.
    const BYTES_PER_LOCAL: u64 = 8;

    /// Translating one byte costs as much as copying this many bytes on average (benchmarked).
    const TRANSLATION_FACTOR: u64 = 448; // = 7 fuel per byte

    /// Validating one byte costs as much as copying this many bytes on average (benchmarked).
    const VALIDATION_FACTOR: u64 = 128; // = 2 fuel per byte

    /// Returns the fuel for copying `len` items of `item_size` bytes each, rounded up.
    fn copy_items(len: usize, item_size: u64) -> u64 {
        usize_to_u64_sat(len)
            .saturating_mul(item_size)
            .div_ceil(Self::BYTES_PER_FUEL)
    }
}

/// Converts `len` to `u64`, saturating on overflow.
fn usize_to_u64_sat(len: usize) -> u64 {
    u64::try_from(len).unwrap_or(u64::MAX)
}

impl FuelCosts for DefaultFuelCosts {
    #[inline]
    fn memory_grow(&self, len: usize) -> u64 {
        Self::copy_items(len, 1)
    }

    #[inline]
    fn memory_copy(&self, len: usize) -> u64 {
        Self::copy_items(len, 1)
    }

    #[inline]
    fn memory_fill(&self, len: usize) -> u64 {
        Self::copy_items(len, 1)
    }

    #[inline]
    fn memory_init(&self, len: usize) -> u64 {
        Self::copy_items(len, 1)
    }

    #[inline]
    fn table_grow(&self, len: usize) -> u64 {
        Self::copy_items(len, Self::BYTES_PER_REF)
    }

    #[inline]
    fn table_copy(&self, len: usize) -> u64 {
        Self::copy_items(len, Self::BYTES_PER_REF)
    }

    #[inline]
    fn table_fill(&self, len: usize) -> u64 {
        Self::copy_items(len, Self::BYTES_PER_REF)
    }

    #[inline]
    fn table_init(&self, len: usize) -> u64 {
        Self::copy_items(len, Self::BYTES_PER_REF)
    }

    #[inline]
    fn translate_func(&self, len: usize) -> u64 {
        Self::copy_items(len, Self::TRANSLATION_FACTOR)
    }

    #[inline]
    fn validate_func(&self, len: usize) -> u64 {
        Self::copy_items(len, Self::VALIDATION_FACTOR)
    }

    #[inline]
    fn zero_locals(&self, len: usize) -> u64 {
        Self::copy_items(len, Self::BYTES_PER_LOCAL)
    }
}

/// Provides either the [`DefaultFuelCosts`] or custom [`FuelCosts`].
#[derive(Default, Clone)]
pub struct FuelCostsProvider {
    /// Optional custom fuel costs.
    custom: Option<Arc<dyn FuelCosts + Send + Sync>>,
}

impl Debug for FuelCostsProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FuelCostsProvider")
            .field("custom", &self.custom.is_some())
            .finish()
    }
}

impl FuelCostsProvider {
    /// Creates a new [`FuelCostsProvider`] from the given custom [`FuelCosts`].
    pub fn custom(costs: impl FuelCosts + Send + Sync + 'static) -> Self {
        Self {
            custom: Some(Arc::new(costs)),
        }
    }

    /// Returns either the custom or the default [`FuelCosts`].
    fn costs(&self) -> &(dyn FuelCosts + Send + Sync) {
        match self.custom.as_deref() {
            Some(costs) => costs,
            None => &DefaultFuelCosts,
        }
    }

    /// Forwards to [`FuelCosts::memory_grow`].
    pub fn memory_grow(&self, len: usize) -> u64 {
        self.costs().memory_grow(len)
    }

    /// Forwards to [`FuelCosts::memory_copy`].
    pub fn memory_copy(&self, len: usize) -> u64 {
        self.costs().memory_copy(len)
    }

    /// Forwards to [`FuelCosts::memory_fill`].
    pub fn memory_fill(&self, len: usize) -> u64 {
        self.costs().memory_fill(len)
    }

    /// Forwards to [`FuelCosts::memory_init`].
    pub fn memory_init(&self, len: usize) -> u64 {
        self.costs().memory_init(len)
    }

    /// Forwards to [`FuelCosts::table_grow`].
    pub fn table_grow(&self, len: usize) -> u64 {
        self.costs().table_grow(len)
    }

    /// Forwards to [`FuelCosts::table_copy`].
    pub fn table_copy(&self, len: usize) -> u64 {
        self.costs().table_copy(len)
    }

    /// Forwards to [`FuelCosts::table_fill`].
    pub fn table_fill(&self, len: usize) -> u64 {
        self.costs().table_fill(len)
    }

    /// Forwards to [`FuelCosts::table_init`].
    pub fn table_init(&self, len: usize) -> u64 {
        self.costs().table_init(len)
    }

    /// Forwards to [`FuelCosts::translate_func`].
    pub fn translate_func(&self, len: usize) -> u64 {
        self.costs().translate_func(len)
    }

    /// Forwards to [`FuelCosts::validate_func`].
    pub fn validate_func(&self, len: usize) -> u64 {
        self.costs().validate_func(len)
    }

    /// Forwards to [`FuelCosts::zero_locals`].
    pub fn zero_locals(&self, len: usize) -> u64 {
        self.costs().zero_locals(len)
    }
}

/// An error that may be encountered when using [`Fuel`].
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum FuelError {
    /// Returned by some [`Fuel`] methods when fuel metering is disabled.
    FuelMeteringDisabled,
    /// Raised when trying to consume more fuel than is available.
    OutOfFuel { required_fuel: u64 },
}

impl Error for FuelError {}

impl fmt::Display for FuelError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FuelMeteringDisabled => write!(f, "fuel metering is disabled"),
            Self::OutOfFuel { required_fuel } => write!(f, "ouf of fuel. required={required_fuel}"),
        }
    }
}

impl FuelError {
    /// Returns an error indicating that fuel metering has been disabled.
    ///
    /// # Note
    ///
    /// This method exists to indicate that this execution path is cold.
    #[cold]
    pub fn fuel_metering_disabled() -> Self {
        Self::FuelMeteringDisabled
    }

    /// Returns an error indicating that too much fuel has been consumed.
    ///
    /// # Note
    ///
    /// This method exists to indicate that this execution path is cold.
    #[cold]
    pub fn out_of_fuel(required_fuel: u64) -> Self {
        Self::OutOfFuel { required_fuel }
    }
}

/// The remaining and consumed fuel counters.
#[derive(Debug)]
pub struct Fuel {
    /// The remaining fuel.
    remaining: u64,
    /// This is `true` if fuel metering is enabled.
    enabled: bool,
    /// The fuel costs.
    costs: FuelCostsProvider,
}

impl Fuel {
    /// Creates a new [`Fuel`].
    pub fn new(enabled: bool, costs: FuelCostsProvider) -> Self {
        Self {
            remaining: 0,
            enabled,
            costs,
        }
    }

    /// Returns `true` if fuel metering is enabled.
    fn is_fuel_metering_enabled(&self) -> bool {
        self.enabled
    }

    /// Returns `Ok` if fuel metering is enabled.
    ///
    /// Returns descriptive [`FuelError`] otherwise.
    ///
    /// # Errors
    ///
    /// If fuel metering is disabled.
    fn check_fuel_metering_enabled(&self) -> Result<(), FuelError> {
        if !self.is_fuel_metering_enabled() {
            return Err(FuelError::fuel_metering_disabled());
        }
        Ok(())
    }

    /// Sets the remaining fuel to `fuel`.
    ///
    /// # Errors
    ///
    /// If fuel metering is disabled.
    pub fn set_fuel(&mut self, fuel: u64) -> Result<(), FuelError> {
        self.check_fuel_metering_enabled()?;
        self.remaining = fuel;
        Ok(())
    }

    /// Returns the remaining fuel.
    ///
    /// # Errors
    ///
    /// If fuel metering is disabled.
    pub fn get_fuel(&self) -> Result<u64, FuelError> {
        self.check_fuel_metering_enabled()?;
        Ok(self.remaining)
    }

    /// Synthetically consumes an amount of [`Fuel`].
    ///
    /// Returns the remaining amount of [`Fuel`] after this operation.
    ///
    /// # Note
    ///
    /// - This does _not_ check if fuel metering is enabled.
    /// - This API is intended for use cases where it is clear that fuel metering is
    ///   enabled and where a check would incur unnecessary overhead in a hot path.
    ///   An example of this is the execution of consume fuel instructions since
    ///   those only exist if fuel metering is enabled.
    ///
    /// # Errors
    ///
    /// If out of fuel.
    #[inline]
    pub fn consume_fuel_unchecked(&mut self, delta: u64) -> Result<u64, FuelError> {
        self.remaining = self
            .remaining
            .checked_sub(delta)
            .ok_or(FuelError::out_of_fuel(delta))?;
        Ok(self.remaining)
    }

    /// Consumes an amount of [`Fuel`].
    ///
    /// Returns the remaining amount of [`Fuel`] after this operation.
    ///
    /// # Errors
    ///
    /// - If fuel metering is disabled.
    /// - If out of fuel.
    pub fn consume_fuel(
        &mut self,
        f: impl FnOnce(&FuelCostsProvider) -> u64,
    ) -> Result<u64, FuelError> {
        self.check_fuel_metering_enabled()?;
        self.consume_fuel_unchecked(f(&self.costs))
    }

    /// Consumes an amount of [`Fuel`] if fuel metering is enabled.
    ///
    /// # Note
    ///
    /// This does nothing if fuel metering is disabled.
    ///
    /// # Errors
    ///
    /// - If out of fuel.
    pub fn consume_fuel_if(
        &mut self,
        f: impl FnOnce(&FuelCostsProvider) -> u64,
    ) -> Result<(), FuelError> {
        if !self.is_fuel_metering_enabled() {
            return Ok(());
        }
        self.consume_fuel_unchecked(f(&self.costs))?;
        Ok(())
    }
}
