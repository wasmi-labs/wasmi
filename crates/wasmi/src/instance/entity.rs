use super::{
    AnyHandleAndEntity,
    DataAddr,
    ElemAddr,
    ExportsIter,
    Extern,
    FuncAddr,
    GlobalAddr,
    HandleAndEntity,
    InstanceLayout,
    MemoryAddr,
    Table0Ptr,
    TableAddr,
    ThinPtr,
    handle::AnyHandle,
};
use crate::{
    ElementSegment,
    Func,
    Global,
    Memory,
    Table,
    collections::Map,
    core::CoreTable,
    memory::DataSegment,
    store::StoreInner,
};
use alloc::{
    alloc::{alloc, dealloc, handle_alloc_error},
    boxed::Box,
};
use core::{
    alloc::Layout,
    mem::{ManuallyDrop, needs_drop, offset_of},
    ptr::{self, NonNull},
};

/// A module instance entity.
///
/// # Note
///
/// This is a dynamically sized type: its `handles` buffer is allocated inline behind the
/// [`InstanceEntityHeader`] instead of behind another pointer. This allows the Wasmi executor to
/// reach a [`AnyHandleAndEntity`] with a single indirection from its thin `Inst` pointer.
///
/// The `#[repr(C)]` is important: it puts `header` at offset 0, which is what lets
/// [`ThinPtr::header`] cast a thin pointer to the allocation into an [`InstanceEntityHeader`],
/// and it puts `handles` at [`HANDLES_OFFSET`], which is what [`InstanceEntityBuilder`] writes
/// to and [`ThinPtr::entry`] reads from.
#[derive(Debug)]
#[repr(C)]
pub struct InstanceEntity {
    header: InstanceEntityHeader,
    handles: [AnyHandleAndEntity],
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

// An `InstanceEntityBuilder` overwrites and deallocates `handles` entries without dropping them,
// so their type must not have drop glue.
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
fn handles_offset(entity: &InstanceEntity) -> usize {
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

impl InstanceEntity {
    /// Creates an uninitialized [`InstanceEntity`].
    pub fn new_uninit() -> Box<Self> {
        InstanceEntityBuilder::new(InstanceLayout::uninit())
            .finish_with(InstanceState::Uninitialized, Map::new())
    }

    /// Returns `true` if the [`InstanceEntity`] has been fully initialized.
    pub fn is_initialized(&self) -> bool {
        matches!(
            self.header.state,
            InstanceState::Initialized | InstanceState::WarmedUp
        )
    }

    /// Returns a shared reference to the [`InstanceLayout`] of `self`.
    #[inline]
    pub fn layout(&self) -> &InstanceLayout {
        self.header.layout()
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

/// Builds an [`InstanceEntity`] in place.
///
/// # Note
///
/// Every pushed handle is written directly to its [`InstanceLayout`] address within the
/// allocation of the [`InstanceEntity`] under construction, so handles of different kinds can be
/// pushed in any order.
///
/// Invariant: for every handle kind `X`, the first `len_X` entries of its group are written.
/// This is what makes reading entries and finishing the [`InstanceEntity`] sound. Dropping an
/// unfinished [`InstanceEntityBuilder`] only deallocates: its header is uninitialized and
/// `handles` entries have no drop glue.
#[derive(Debug)]
pub struct InstanceEntityBuilder {
    /// The allocation of [`layout_for_handles`]`(layout.len_handles())` bytes.
    ptr: NonNull<u8>,
    /// The [`InstanceLayout`] of the [`InstanceEntity`] under construction.
    layout: InstanceLayout,
    /// The number of pushed [`Memory`] handles.
    len_memories: u32,
    /// The number of pushed [`Global`] handles.
    len_globals: u32,
    /// The number of pushed [`Table`] handles.
    len_tables: u32,
    /// The number of pushed [`Func`] handles.
    len_funcs: u32,
    /// The number of pushed [`ElementSegment`] handles.
    len_elems: u32,
    /// The number of pushed [`DataSegment`] handles.
    len_datas: u32,
}

impl InstanceEntityBuilder {
    /// Creates a new [`InstanceEntityBuilder`] for an [`InstanceEntity`] with `layout`.
    pub fn new(layout: InstanceLayout) -> Self {
        let alloc_layout = layout_for_handles(layout.len_handles() as usize);
        // Safety: `alloc_layout` has a non-zero size since `InstanceEntityHeader` is non-empty.
        let Some(ptr) = NonNull::new(unsafe { alloc(alloc_layout) }) else {
            handle_alloc_error(alloc_layout)
        };
        Self {
            ptr,
            layout,
            len_memories: 0,
            len_globals: 0,
            len_tables: 0,
            len_funcs: 0,
            len_elems: 0,
            len_datas: 0,
        }
    }

    /// Returns a pointer to the entry of the trailing `handles` buffer at `addr`.
    ///
    /// # Note
    ///
    /// `addr` is in bounds since every [`InstanceLayout`] address is below its `len_handles`.
    fn entry(&self, addr: impl Into<u32>) -> NonNull<AnyHandleAndEntity> {
        let index = addr.into();
        debug_assert!(index < self.layout.len_handles());
        // Safety: `HANDLES_OFFSET` and `index` are within the allocation as noted above.
        unsafe {
            self.ptr
                .byte_add(HANDLES_OFFSET)
                .cast::<AnyHandleAndEntity>()
                .add(index as usize)
        }
    }

    /// Finishes constructing the [`InstanceEntity`] with its `exports`.
    ///
    /// # Panics
    ///
    /// If not all handles of the [`InstanceLayout`] have been pushed.
    pub fn finish(self, exports: Map<Box<str>, Extern>) -> Box<InstanceEntity> {
        self.finish_with(InstanceState::Initialized, exports)
    }

    /// Finishes constructing the [`InstanceEntity`] in `state`.
    ///
    /// # Panics
    ///
    /// If not all handles of the [`InstanceLayout`] have been pushed.
    fn finish_with(
        self,
        state: InstanceState,
        exports: Map<Box<str>, Extern>,
    ) -> Box<InstanceEntity> {
        let layout = self.layout;
        assert!(
            self.len_memories == layout.len_memories()
                && self.len_globals == layout.len_globals()
                && self.len_tables == layout.len_tables()
                && self.len_funcs == layout.len_funcs()
                && self.len_elems == layout.len_elems()
                && self.len_datas == layout.len_datas(),
            "missing handles for the instance under construction",
        );
        let this = ManuallyDrop::new(self);
        let ptr = this.ptr;
        let len = layout.len_handles();
        let header = InstanceEntityHeader {
            len_handles: len,
            state,
            exports,
            layout,
            table0: None,
        };
        // Safety: the allocation reserves the header at offset 0, properly aligned.
        unsafe { ptr.cast::<InstanceEntityHeader>().write(header) };
        // Note: this fat-pointer cast is the stable-Rust replacement for the unstable
        //       `ptr::from_raw_parts`. Source and target metadata are both the trailing
        //       slice length, so the cast preserves it.
        let ptr =
            ptr::slice_from_raw_parts_mut(ptr.as_ptr().cast::<AnyHandleAndEntity>(), len as usize)
                as *mut InstanceEntity;
        // Safety: `ptr` points to an `InstanceEntity` allocated with the global allocator using
        //         `layout_for_handles(len)`, which is asserted to be the very layout that `Box`
        //         will use to deallocate it again. Its header was just written and all of its
        //         handles have been written as asserted above.
        let entity = unsafe { Box::from_raw(ptr) };
        // Pins the assumption that the entire `ThinPtr<InstanceEntity>` API rests on: that
        // `#[repr(C)]` places `handles` at the offset the buffer was written to. This is
        // checked unconditionally since it costs a single comparison per instantiation.
        assert_eq!(
            handles_offset(&entity),
            HANDLES_OFFSET,
            "unexpected offset of the trailing instance handles buffer",
        );
        // Note: unlike the assert above this only guards `Box`'s deallocation, which is local
        //       to this type, and therefore stays a `debug_assert`.
        debug_assert_eq!(
            Layout::for_value::<InstanceEntity>(&entity),
            layout_for_handles(len as usize)
        );
        entity
    }
}

impl Drop for InstanceEntityBuilder {
    fn drop(&mut self) {
        let alloc_layout = layout_for_handles(self.layout.len_handles() as usize);
        // Safety: `ptr` was allocated with this layout in `InstanceEntityBuilder::new` and there
        //         is nothing to drop: the header is uninitialized and entries have no drop glue.
        unsafe { dealloc(self.ptr.as_ptr(), alloc_layout) }
    }
}

macro_rules! impl_push_handle {
    (
        $( pub fn $push:ident(&mut self, handle: $handle:ident) = ($len:ident, $addr:ident) );* $(;)?
    ) => {
        $(
            #[doc = concat!("Pushes a [`", stringify!($handle), "`] to the [`InstanceEntity`] under construction.")]
            ///
            /// # Panics
            ///
            #[doc = concat!("If all [`", stringify!($handle), "`] handles have already been pushed.")]
            pub fn $push(&mut self, handle: $handle) {
                let Some(addr) = self.layout.$addr(self.$len) else {
                    panic!(concat!("too many `", stringify!($handle), "` handles"))
                };
                let entry = AnyHandleAndEntity::new(AnyHandle::from(handle));
                // Safety: overwriting an entry has nothing to drop.
                unsafe { self.entry(addr).write(entry) };
                self.$len += 1;
            }
        )*
    };
}
impl InstanceEntityBuilder {
    impl_push_handle! {
        pub fn push_memory(&mut self, handle: Memory) = (len_memories, memory_addr);
        pub fn push_global(&mut self, handle: Global) = (len_globals, global_addr);
        pub fn push_table(&mut self, handle: Table) = (len_tables, table_addr);
        pub fn push_func(&mut self, handle: Func) = (len_funcs, func_addr);
        pub fn push_element_segment(&mut self, handle: ElementSegment) = (len_elems, elem_addr);
        pub fn push_data_segment(&mut self, handle: DataSegment) = (len_datas, data_addr);
    }
}

macro_rules! impl_get_handle {
    (
        $( pub fn $get:ident(&self, index: u32) -> $handle:ident = ($len:ident, $addr:ident) );* $(;)?
    ) => {
        $(
            #[doc = concat!("Returns the [`", stringify!($handle), "`] at `index`.")]
            ///
            /// # Panics
            ///
            #[doc = concat!("If no [`", stringify!($handle), "`] has been pushed for `index`.")]
            pub fn $get(&self, index: u32) -> $handle {
                let Some(addr) = self.layout.$addr(index).filter(|_| index < self.$len) else {
                    panic!("missing `{}` at index: {index}", stringify!($handle))
                };
                // Safety: `addr` is in the group of `$handle` and its entry has been written.
                unsafe { self.entry(addr).as_ref().as_typed_ref::<$handle>() }.handle()
            }
        )*
    };
}
impl InstanceEntityBuilder {
    impl_get_handle! {
        pub fn get_memory(&self, index: u32) -> Memory = (len_memories, memory_addr);
        pub fn get_global(&self, index: u32) -> Global = (len_globals, global_addr);
        pub fn get_table(&self, index: u32) -> Table = (len_tables, table_addr);
        pub fn get_func(&self, index: u32) -> Func = (len_funcs, func_addr);
    }
}

/// Introspection for the unit tests of the [`InstanceEntity`] allocation.
///
/// The trailing buffer and its length are private since nothing but [`InstanceEntityBuilder`]
/// and the [`ThinPtr`] API may rely on them, yet both are exactly what the allocation tests
/// need to observe.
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
