#[cfg(doc)]
use super::InstanceLayout;
use super::{AnyHandleAndEntity, InstanceEntity, InstanceEntityRepr};
use crate::{ElementSegment, Extern, Func, Global, Memory, Module, Table, memory::DataSegment};
use alloc::boxed::Box;
use core::mem::MaybeUninit;

/// An [`InstanceEntity`] under construction.
///
/// # Note
///
/// Handles are written directly into their final positions according
/// to the [`InstanceLayout`]. Each handle group is initialized
/// sequentially and independently of the other groups.
#[derive(Debug)]
pub struct InstanceEntityBuilder {
    entity: Box<InstanceEntityRepr<MaybeUninit<AnyHandleAndEntity>>>,
    initialized: InitializedHandles,
}

/// The number of initialized items per entity type in the instance layout.
#[derive(Debug, Default)]
struct InitializedHandles {
    memories: u32,
    globals: u32,
    tables: u32,
    funcs: u32,
    elems: u32,
    datas: u32,
}

impl InstanceEntityBuilder {
    /// Allocates the instance header and all its handle slots.
    pub fn new(module: &Module) -> Self {
        let layout = *module.instance_layout();
        Self {
            entity: InstanceEntityRepr::alloc(layout, layout.len_handles()),
            initialized: InitializedHandles::default(),
        }
    }

    /// Registers a named export in the instance header.
    pub fn push_export(&mut self, name: &str, value: Extern) {
        let exports = &mut self.entity.header.exports;
        if let Some(old) = exports.get(name) {
            panic!("tried to register {value:?} for name {name} already used by {old:?}")
        }
        exports.insert(name.into(), value);
    }

    /// Finishes construction of the [`InstanceEntity`].
    ///
    /// # Panics
    ///
    /// If any handle group has not been fully initialized.
    pub fn finish(self) -> Box<InstanceEntity> {
        let layout = self.entity.header.layout();
        let counts = self.initialized;
        assert_eq!(counts.memories, layout.len_memories());
        assert_eq!(counts.globals, layout.len_globals());
        assert_eq!(counts.tables, layout.len_tables());
        assert_eq!(counts.funcs, layout.len_funcs());
        assert_eq!(counts.elems, layout.len_elems());
        assert_eq!(counts.datas, layout.len_datas());
        // Safety: the groups are disjoint and cover the allocation. Each initialized
        //         prefix now spans its whole group and holds the expected handle kind.
        unsafe { self.entity.finish() }
    }
}

macro_rules! impl_push_handles {
    (
        $(
            fn $push:ident(&mut self, handle: $ty:ident) { count: $count:ident, addr: $addr:ident }
        )*
    ) => {
        $(
            #[doc = concat!("Appends a [`", stringify!($ty), "`] to its group.")]
            pub fn $push(&mut self, handle: $ty) {
                let index = self.initialized.$count;
                let addr = self.entity.header.layout().$addr(index)
                    .expect(concat!("too many ", stringify!($ty), " handles"));
                self.entity.handles[u32::from(addr) as usize]
                    .write(AnyHandleAndEntity::new(handle.into()));
                self.initialized.$count += 1;
            }
        )*
    };
}
impl InstanceEntityBuilder {
    impl_push_handles! {
        fn push_memory(&mut self, handle: Memory) { count: memories, addr: memory_addr }
        fn push_global(&mut self, handle: Global) { count: globals, addr: global_addr }
        fn push_table(&mut self, handle: Table) { count: tables, addr: table_addr }
        fn push_func(&mut self, handle: Func) { count: funcs, addr: func_addr }
        fn push_element_segment(&mut self, handle: ElementSegment) { count: elems, addr: elem_addr }
        fn push_data_segment(&mut self, handle: DataSegment) { count: datas, addr: data_addr }
    }
}

macro_rules! impl_get_handles {
    (
        $(
            fn $get:ident(&self) -> $ty:ident { count: $count:ident, addr: $addr:ident }
        )*
    ) => {
        $(
            #[doc = concat!("Returns the [`", stringify!($ty), "`] at `index`.")]
            #[doc = ""]
            #[doc = "# Panics"]
            #[doc = ""]
            #[doc = "If the handle at `index` has not been initialized."]
            pub fn $get(&self, index: u32) -> $ty {
                assert!(
                    index < self.initialized.$count,
                    "missing {} at index: {index}",
                    stringify!($ty),
                );
                let addr = self.entity.header.layout().$addr(index)
                    .expect("invalid instance handle index");
                let slot = &self.entity.handles[u32::from(addr) as usize];
                // Safety: the paired push method writes a handle of this type at
                //         this address before advancing the initialized prefix.
                unsafe { slot.assume_init_ref().as_typed_ref::<$ty>().handle() }
            }
        )*
    };
}
impl InstanceEntityBuilder {
    impl_get_handles! {
        fn get_memory(&self) -> Memory { count: memories, addr: memory_addr }
        fn get_global(&self) -> Global { count: globals, addr: global_addr }
        fn get_table(&self) -> Table { count: tables, addr: table_addr }
        fn get_func(&self) -> Func { count: funcs, addr: func_addr }
    }
}
