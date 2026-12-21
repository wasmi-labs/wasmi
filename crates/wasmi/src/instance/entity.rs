use super::{
    AnyHandleAndEntity,
    DataAddr,
    ElemAddr,
    ExportsIter,
    Extern,
    FuncAddr,
    GlobalAddr,
    HandleAndEntity,
    InstanceEntityBuilder,
    InstanceLayout,
    MemoryAddr,
    Table0Ptr,
    TableAddr,
    ThinPtr,
};
use crate::{
    ElementSegment,
    Func,
    Global,
    Memory,
    Module,
    Table,
    collections::Map,
    core::CoreTable,
    memory::DataSegment,
    store::StoreInner,
};
use alloc::{
    alloc::{alloc, handle_alloc_error},
    boxed::Box,
    vec::Vec,
};
use core::{
    alloc::Layout,
    mem::{MaybeUninit, needs_drop, offset_of},
    ptr::{self, NonNull},
};

/// A module instance entity.
///
/// # Note
///
/// This is a dynamically sized type: its `handles` buffer is allocated inline behind the
/// [`InstanceEntityHeader`] instead of behind another pointer. This allows the Wasmi executor
/// to reach an [`AnyHandleAndEntity`] with a single indirection from its thin `Inst` pointer.
///
/// During construction `T` is `MaybeUninit<AnyHandleAndEntity>` so that handles can be
/// initialized directly in their final positions. Once all handles have been initialized,
/// the allocation is converted into an `InstanceEntity<AnyHandleAndEntity>` without copying.
///
/// The `#[repr(C)]` is important: it puts `header` at offset 0, which is what lets
/// [`ThinPtr::header`] cast a thin pointer to the allocation into an [`InstanceEntityHeader`].
/// Since [`MaybeUninit<T>`] has the same size and alignment as `T`, both representations
/// place `handles` at [`HANDLES_OFFSET`], which is where [`ThinPtr::entry`] reads from.
#[derive(Debug)]
#[repr(C)]
pub struct InstanceEntity<T = AnyHandleAndEntity> {
    header: InstanceEntityHeader,
    handles: [T],
}

/// The sized header preceding the trailing `handles` buffer of an [`InstanceEntity`].
#[derive(Debug)]
#[repr(C)]
struct InstanceEntityHeader {
    /// The number of items in the trailing `handles` buffer.
    ///
    /// This is stored so that a [`ThinPtr<InstanceEntity>`] can rebuild its fat reference in
    /// [`ThinPtr::as_ref`].
    ///
    /// [`ThinPtr<InstanceEntity>`]: ThinPtr
    len_handles: u32,
    state: InstanceState,
    exports: Map<Box<str>, Extern>,
    layout: InstanceLayout,
    table0: Option<Table0Ptr>,
}

/// The byte offset of the `handles` buffer within an [`InstanceEntity`] allocation.
///
/// # Note
///
/// `offset_of!` rejects the unsized `handles` field on stable Rust: that is the unstable
/// `offset_of_slice` feature. Since `[T]` has the alignment of `T`, and so does `[T; 0]`, the
/// `#[repr(C)]` layout algorithm places both at the very same offset, which makes the sized
/// twin below yield exactly what `offset_of!(InstanceEntity, handles)` would.
const HANDLES_OFFSET: usize = {
    #[repr(C)]
    struct HandlesOffset {
        header: InstanceEntityHeader,
        handles: [AnyHandleAndEntity; 0],
    }
    offset_of!(HandlesOffset, handles)
};

// Note: dropping a partially initialized instance does not drop
//       handles already written into its `MaybeUninit` slots.
//       Therefore instance handles must not require drop glue.
const _: () = assert!(!needs_drop::<AnyHandleAndEntity>());

/// The state of an [`InstanceEntity`].
#[derive(Debug, Copy, Clone)]
pub enum InstanceState {
    /// The instance is in an uninitialized state.
    Uninitialized,
    /// The instance has been initialized.
    Initialized,
    /// The instance has been initialized and its cache has been warmed up.
    WarmedUp,
}

/// Aborts the allocation of an [`InstanceEntity`] whose `handles` buffer is too large.
fn too_many_handles(len: usize) -> ! {
    panic!("out of memory: too many instance handles: {len}")
}

/// Returns the [`Layout`] of an [`InstanceEntity`] with a trailing buffer of `len` handles.
///
/// # Panics
///
/// If the resulting [`Layout`] exceeds the address space.
fn layout_for_handles(len: usize) -> Layout {
    let Ok(array) = Layout::array::<AnyHandleAndEntity>(len) else {
        too_many_handles(len)
    };
    let Ok((layout, offset)) = Layout::new::<InstanceEntityHeader>().extend(array) else {
        too_many_handles(len)
    };
    debug_assert_eq!(offset, HANDLES_OFFSET);
    layout.pad_to_align()
}

/// Returns the byte offset of the trailing `handles` buffer within `entity`.
///
/// # Note
///
/// Unlike [`HANDLES_OFFSET`], which is derived from a sized twin, this is what `#[repr(C)]`
/// actually computed for the dynamically sized [`InstanceEntity`].
fn handles_offset<T>(entity: &InstanceEntity<T>) -> usize {
    (&raw const entity.handles).cast::<u8>().addr() - ptr::from_ref(entity).cast::<u8>().addr()
}

impl InstanceEntityHeader {
    /// Returns the number of items in the trailing `handles` buffer.
    #[inline]
    fn len_handles(&self) -> u32 {
        self.len_handles
    }

    /// Returns a shared reference to the [`InstanceLayout`].
    #[inline]
    fn layout(&self) -> &InstanceLayout {
        &self.layout
    }
}

impl<T> InstanceEntity<T> {
    /// Returns the layout shared by all instances of the module.
    #[inline]
    pub fn layout(&self) -> &InstanceLayout {
        self.header.layout()
    }
}

/// The header is initialized immediately and owns the exports even on early return.
pub(super) type UninitInstanceEntityInner = InstanceEntity<MaybeUninit<AnyHandleAndEntity>>;

impl UninitInstanceEntityInner {
    /// Allocates the final instance with space for `len_handles` entries.
    pub(super) fn alloc(layout: InstanceLayout, len_handles: u32) -> Box<Self> {
        let len = len_handles as usize;
        let header = InstanceEntityHeader {
            len_handles,
            state: InstanceState::Uninitialized,
            exports: Map::new(),
            layout,
            table0: None,
        };
        let alloc_layout = layout_for_handles(len);
        // Safety: `alloc_layout` has a non-zero size since `InstanceEntityHeader` is non-empty.
        let Some(ptr) = NonNull::new(unsafe { alloc(alloc_layout) }) else {
            handle_alloc_error(alloc_layout)
        };
        // Safety: the header is at offset zero in a fresh, suitably aligned allocation.
        unsafe { ptr.cast::<InstanceEntityHeader>().write(header) };
        // Note: this fat-pointer cast is the stable-Rust replacement for the
        //       unstable `ptr::from_raw_parts`. Source and target metadata
        //       are both the trailing slice length.
        let ptr = ptr::slice_from_raw_parts_mut(
            ptr.as_ptr().cast::<MaybeUninit<AnyHandleAndEntity>>(),
            len,
        ) as *mut Self;
        // Safety: the header is initialized and the trailing `MaybeUninit`
        //         entries permit uninitialized memory. The allocation uses
        //         the global allocator with the same size and alignment
        //         that `Box` uses for deallocation.
        let entity = unsafe { Box::from_raw(ptr) };
        assert_eq!(
            handles_offset(&entity),
            HANDLES_OFFSET,
            "unexpected offset of the trailing instance handles buffer",
        );
        debug_assert_eq!(Layout::for_value::<Self>(&entity), alloc_layout);
        entity
    }

    /// Converts the allocation into an [`InstanceEntity`] without copying
    /// its handles or changing its [`InstanceState`].
    ///
    /// # Safety
    ///
    /// Every handle slot must contain an initialized handle of the
    /// corresponding kind according to the instance layout.
    unsafe fn assume_init_handles(self: Box<Self>) -> Box<InstanceEntity> {
        let ptr = Box::into_raw(self) as *mut InstanceEntity;
        // Safety: both repr(C) types have the same header, tail offset, alignment
        //         and slice length. MaybeUninit preserves the element layout and
        //         the caller guarantees that every element is valid.
        unsafe { Box::from_raw(ptr) }
    }
}

impl InstanceEntity {
    /// Creates a header-only placeholder for a reserved instance handle.
    pub fn new_uninit() -> Box<Self> {
        let entity = UninitInstanceEntityInner::alloc(InstanceLayout::uninit(), 0);
        // Safety: there are no slots. Keep the logical state uninitialized.
        unsafe { entity.assume_init_handles() }
    }

    /// Creates an initialized [`InstanceEntity`].
    pub(super) fn new_init<I>(
        exports: Map<Box<str>, Extern>,
        layout: InstanceLayout,
        handles: I,
    ) -> Box<Self>
    where
        I: IntoIterator<Item = AnyHandleAndEntity, IntoIter: ExactSizeIterator>,
    {
        Self::alloc(InstanceState::Initialized, exports, layout, handles)
    }

    /// Allocates a new [`InstanceEntity`] with the trailing `handles` buffer.
    ///
    /// # Panics
    ///
    /// If `handles` yields more items than fit into a `u32`.
    fn alloc<I>(
        state: InstanceState,
        exports: Map<Box<str>, Extern>,
        layout: InstanceLayout,
        handles: I,
    ) -> Box<Self>
    where
        I: IntoIterator<Item = AnyHandleAndEntity>,
    {
        let handles = Vec::from_iter(handles);
        let len = handles.len();
        let Ok(len_handles) = u32::try_from(len) else {
            too_many_handles(len)
        };
        let header = InstanceEntityHeader {
            len_handles,
            state,
            exports,
            layout,
            table0: None,
        };
        let alloc_layout = layout_for_handles(len);
        // Safety: `alloc_layout` has a non-zero size since `InstanceEntityHeader` is non-empty.
        let Some(ptr) = NonNull::new(unsafe { alloc(alloc_layout) }) else {
            handle_alloc_error(alloc_layout)
        };
        // Safety: `ptr` is a fresh allocation of `alloc_layout` bytes, which reserves the
        //         header at offset 0 and `len` handles at `HANDLES_OFFSET`, both properly
        //         aligned. Copying the entries out of `handles` moves them since
        //         `AnyHandleAndEntity` has no drop glue, so dropping the `Vec` afterwards
        //         releases only its buffer.
        unsafe {
            ptr.cast::<InstanceEntityHeader>().write(header);
            ptr.byte_add(HANDLES_OFFSET)
                .cast::<AnyHandleAndEntity>()
                .copy_from_nonoverlapping(NonNull::from(handles.as_slice()).cast(), len);
        }
        // Note: this fat-pointer cast is the stable-Rust replacement for the unstable
        //       `ptr::from_raw_parts`. Source and target metadata are both the trailing
        //       slice length, so the cast preserves it.
        let ptr = ptr::slice_from_raw_parts_mut(ptr.as_ptr().cast::<AnyHandleAndEntity>(), len)
            as *mut InstanceEntity;
        // Safety: `ptr` points to a fully initialized `InstanceEntity` allocated with the
        //         global allocator using `alloc_layout`, which is asserted to be the very
        //         layout that `Box` will use to deallocate it again.
        let entity = unsafe { Box::from_raw(ptr) };
        // Pins the assumption that the entire `ThinPtr<InstanceEntity>` API rests on: that
        // `#[repr(C)]` places `handles` at the offset the buffer was just written to. This is
        // checked unconditionally since it costs a single comparison per instantiation.
        assert_eq!(
            handles_offset(&entity),
            HANDLES_OFFSET,
            "unexpected offset of the trailing instance handles buffer",
        );
        // Note: unlike the assert above this only guards `Box`'s deallocation, which is local
        //       to this type, and therefore stays a `debug_assert`.
        debug_assert_eq!(Layout::for_value::<Self>(&entity), alloc_layout);
        entity
    }

    /// Creates a new [`InstanceEntityBuilder`].
    pub fn build(module: &Module) -> InstanceEntityBuilder {
        InstanceEntityBuilder::new(module)
    }

    /// Returns `true` if the [`InstanceEntity`] has been fully initialized.
    pub fn is_initialized(&self) -> bool {
        matches!(
            self.header.state,
            InstanceState::Initialized | InstanceState::WarmedUp
        )
    }

    /// Returns the [`AnyHandleAndEntity`] entry for `addr` if any.
    #[inline]
    fn entry(&self, addr: impl Into<u32>) -> Option<&AnyHandleAndEntity> {
        self.handles.get(addr.into() as usize)
    }

    /// Warms up the entity cache of every handle so that execution never resolves lazily.
    ///
    /// This must be called once before the [`InstanceEntity`] is used for execution, followed
    /// by [`StoreInner::warmup_instance_funcs`] once `self` has been moved into its store.
    ///
    /// [`StoreInner::warmup_instance_funcs`]: crate::store::StoreInner::warmup_instance_funcs
    pub fn warmup(&mut self, store: &mut StoreInner) {
        assert!(
            !matches!(self.header.state, InstanceState::Uninitialized),
            "must not warm-up the cache of an uninitialized instance",
        );
        if matches!(self.header.state, InstanceState::WarmedUp) {
            // Nothing to do as the instance already has warmed-up its cache.
            return;
        }
        self.header.state = InstanceState::WarmedUp;
        let layout = self.header.layout;
        macro_rules! warmup {
            ($addr:ident, $handle:ty) => {{
                let mut index = 0;
                while let Some(addr) = layout.$addr(index) {
                    let entry = &mut self.handles[u32::from(addr) as usize];
                    // Safety: the `InstanceLayout` only yields addresses of its own group.
                    let entry = unsafe { entry.as_typed_mut::<$handle>() };
                    entry.warmup(store);
                    index += 1;
                }
            }};
        }
        warmup!(memory_addr, Memory);
        warmup!(global_addr, Global);
        warmup!(table_addr, Table);
        warmup!(func_addr, Func);
        warmup!(elem_addr, ElementSegment);
        warmup!(data_addr, DataSegment);
        // initialize `table0`
        if let Some(addr) = self.header.layout.table_addr(0) {
            let entry = &self.handles[u32::from(addr) as usize];
            // Safety: the `InstanceLayout` only yields addresses of its own group.
            let entry = unsafe { entry.as_typed_ref::<Table>() };
            self.header.table0 = Some(Table0Ptr::new(entry.entity()));
        }
    }

    /// Returns the [`Memory`] at the `addr` if any.
    #[inline]
    pub fn get_memory(&self, addr: MemoryAddr) -> Option<Memory> {
        let entry = self.entry(addr)?;
        // Safety: `addr` is a `MemoryAddr` and thus addresses a [`Memory`] entry.
        Some(unsafe { entry.as_typed_ref::<Memory>() }.handle())
    }

    /// Returns the [`Table`] at the `addr` if any.
    #[inline]
    pub fn get_table(&self, addr: TableAddr) -> Option<Table> {
        let entry = self.entry(addr)?;
        // Safety: `addr` is a `TableAddr` and thus addresses a [`Table`] entry.
        Some(unsafe { entry.as_typed_ref::<Table>() }.handle())
    }

    /// Returns the [`Global`] at the `addr` if any.
    #[inline]
    pub fn get_global(&self, addr: GlobalAddr) -> Option<Global> {
        let entry = self.entry(addr)?;
        // Safety: `addr` is a `GlobalAddr` and thus addresses a [`Global`] entry.
        Some(unsafe { entry.as_typed_ref::<Global>() }.handle())
    }

    /// Returns the [`Func`] at the `addr` if any.
    #[inline]
    pub fn get_func(&self, addr: FuncAddr) -> Option<Func> {
        let entry = self.entry(addr)?;
        // Safety: `addr` is a `FuncAddr` and thus addresses a [`Func`] entry.
        Some(unsafe { entry.as_typed_ref::<Func>() }.handle())
    }

    /// Returns the [`DataSegment`] at the `addr` if any.
    #[inline]
    pub fn get_data(&self, addr: DataAddr) -> Option<DataSegment> {
        let entry = self.entry(addr)?;
        // Safety: `addr` is a `DataAddr` and thus addresses a [`DataSegment`] entry.
        Some(unsafe { entry.as_typed_ref::<DataSegment>() }.handle())
    }

    /// Returns the [`ElementSegment`] at the `addr` if any.
    #[inline]
    pub fn get_elem(&self, addr: ElemAddr) -> Option<ElementSegment> {
        let entry = self.entry(addr)?;
        // Safety: `addr` is a `ElemAddr` and thus addresses a [`ElementSegment`] entry.
        Some(unsafe { entry.as_typed_ref::<ElementSegment>() }.handle())
    }

    /// Returns the value exported to the given `name` if any.
    pub fn get_export(&self, name: &str) -> Option<Extern> {
        self.header.exports.get(name).copied()
    }

    /// Returns an iterator over the exports of the [`Instance`].
    ///
    /// The order of the yielded exports is not specified.
    ///
    /// [`Instance`]: super::Instance
    pub fn exports(&self) -> ExportsIter<'_> {
        ExportsIter::new(self.header.exports.iter())
    }
}

/// Introspection for the unit tests of the [`InstanceEntity`] allocation.
///
/// The allocation tests inspect both the actual slice and the length stored in the header.
#[cfg(test)]
impl InstanceEntity {
    /// Returns the trailing `handles` buffer of `self`.
    pub(super) fn handles(&self) -> &[AnyHandleAndEntity] {
        &self.handles
    }

    /// Returns the buffer length stored in the header of `self`.
    pub(super) fn len_handles(&self) -> u32 {
        self.header.len_handles()
    }
}

/// The thin-pointer API of [`InstanceEntity`].
///
/// # Note
///
/// This is what the Wasmi executor uses to access an [`InstanceEntity`] from its `Inst`
/// register. Only [`ThinPtr::as_ref`] reconstructs the fat [`InstanceEntity`] reference; every
/// other method works off the thin pointer alone.
///
/// [`ThinPtr::entry`] does read the trailing buffer length for its bounds check, but that load
/// is not the indirection this design removes: it is off the address-dependency chain of the
/// returned entry, and it disappears entirely at the executor's call sites, which discard the
/// `None` case via `unreachable_unchecked!`.
impl ThinPtr<InstanceEntity> {
    /// Returns a shared reference to the [`InstanceEntityHeader`] of the pointee.
    ///
    /// # Safety
    ///
    /// Same as for [`ThinPtr::as_ref`].
    #[inline]
    unsafe fn header<'a>(self) -> &'a InstanceEntityHeader {
        // Safety: guaranteed by the caller.
        unsafe { self.cast::<InstanceEntityHeader>().as_ref() }
    }

    /// Returns a pointer to the first entry of the trailing `handles` buffer of the pointee.
    ///
    /// # Safety
    ///
    /// Same as for [`ThinPtr::as_ref`].
    ///
    /// # Note
    ///
    /// This is the only place that knows where the trailing buffer starts. Deriving it from
    /// the [`InstanceEntityHeader`] reference instead would be undefined behavior since that
    /// reference only spans the header.
    #[inline]
    unsafe fn handles(self) -> NonNull<AnyHandleAndEntity> {
        // Safety: guaranteed by the caller: `HANDLES_OFFSET` is within the pointee's
        //         allocation, or one past its end for an instance without handles.
        unsafe { self.cast::<u8>().byte_add(HANDLES_OFFSET).cast() }
    }

    /// Returns a shared reference to the [`AnyHandleAndEntity`] at `addr` if any.
    ///
    /// # Safety
    ///
    /// Same as for [`ThinPtr::as_ref`].
    #[inline]
    unsafe fn entry(self, addr: u32) -> Option<NonNull<AnyHandleAndEntity>> {
        // Safety: guaranteed by the caller.
        if addr >= unsafe { self.header() }.len_handles() {
            return None;
        }
        // Safety: guaranteed by the caller and the bounds check above.
        Some(unsafe { self.handles().add(addr as usize) })
    }

    /// Returns a shared reference to the [`InstanceLayout`] of the pointee.
    ///
    /// # Safety
    ///
    /// Same as for [`ThinPtr::as_ref`].
    #[inline]
    pub unsafe fn layout<'a>(self) -> &'a InstanceLayout {
        // Safety: guaranteed by the caller.
        unsafe { self.header() }.layout()
    }

    /// Returns the cached entity pointer for `(table 0)` if any.
    pub unsafe fn get_table0(self) -> Option<NonNull<CoreTable>> {
        unsafe { self.header() }.table0.map(Table0Ptr::get)
    }

    /// Returns a shared reference to the [`InstanceEntity`] pointee.
    ///
    /// # Safety
    ///
    /// The caller must ensure that `self` points to a live [`InstanceEntity`] that outlives
    /// `'a` and that is not mutably accessed for the duration of `'a`.
    ///
    /// # Note
    ///
    /// Prefer any of the other methods where possible: rebuilding the fat [`InstanceEntity`]
    /// reference requires reading its trailing buffer length.
    #[inline]
    pub unsafe fn as_ref<'a>(self) -> &'a InstanceEntity {
        // Safety: the raw field projection avoids forming an `&InstanceEntityHeader`, which
        //         would shrink provenance to the header and make the `handles` tail derived
        //         from it out of bounds.
        let len_handles = unsafe {
            (&raw const (*self.cast::<InstanceEntityHeader>().as_ptr()).len_handles).read()
        };
        let ptr = ptr::slice_from_raw_parts(
            self.cast::<AnyHandleAndEntity>().as_ptr(),
            len_handles as usize,
        ) as *const InstanceEntity;
        // Safety: guaranteed by the caller.
        unsafe { &*ptr }
    }
}

macro_rules! impl_get_entry {
    (
        $(
            $(#[$attr:meta])*
            pub unsafe fn $get:ident(self, addr: $addr_ty:ty) -> Option<NonNull<HandleAndEntity<$handle:ty>>>;
        )*
    ) => {
        $(
            $(#[$attr])*
            ///
            /// # Safety
            ///
            /// In addition to the requirements of [`ThinPtr::as_ref`] the caller must ensure
            #[doc = concat!("that the entry at `addr` stores a [`", stringify!($handle), "`] handle.")]
            /// Wasmi's translation guarantees this for every address encoded into a Wasmi IR
            /// operator.
            #[inline]
            pub unsafe fn $get(self, addr: $addr_ty) -> Option<NonNull<HandleAndEntity<$handle>>> {
                // Safety: guaranteed by the caller.
                let entry = unsafe { self.entry(u32::from(addr)) }?;
                // Safety: guaranteed by the caller.
                let typed = unsafe { AnyHandleAndEntity::into_typed_ptr::<$handle>(entry) };
                Some(typed)
            }
        )*
    };
}

impl ThinPtr<InstanceEntity> {
    impl_get_entry! {
        /// Returns the [`HandleAndEntity`] of the [`Memory`] at `addr`.
        pub unsafe fn get_memory(self, addr: MemoryAddr) -> Option<NonNull<HandleAndEntity<Memory>>>;
        /// Returns the [`HandleAndEntity`] of the [`Global`] at `addr`.
        pub unsafe fn get_global(self, addr: GlobalAddr) -> Option<NonNull<HandleAndEntity<Global>>>;
        /// Returns the [`HandleAndEntity`] of the [`Table`] at `addr`.
        pub unsafe fn get_table(self, addr: TableAddr) -> Option<NonNull<HandleAndEntity<Table>>>;
        /// Returns the [`HandleAndEntity`] of the [`Func`] at `addr`.
        pub unsafe fn get_func(self, addr: FuncAddr) -> Option<NonNull<HandleAndEntity<Func>>>;
        /// Returns the [`HandleAndEntity`] of the [`ElementSegment`] at `addr`.
        pub unsafe fn get_elem(self, addr: ElemAddr) -> Option<NonNull<HandleAndEntity<ElementSegment>>>;
        /// Returns the [`HandleAndEntity`] of the [`DataSegment`] at `addr`.
        pub unsafe fn get_data(self, addr: DataAddr) -> Option<NonNull<HandleAndEntity<DataSegment>>>;
    }
}
