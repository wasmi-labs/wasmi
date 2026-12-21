use super::{
    InstanceEntity,
    entity::{InstanceState, UninitInstanceEntity},
};
use crate::{
    ElementSegment,
    Extern,
    Func,
    Global,
    Memory,
    Table,
    collections::Map,
    instance::{AnyHandleAndEntity, InstanceLayout, handle::AnyHandle},
    memory::DataSegment,
};
use alloc::boxed::Box;

/// A module instance entity builder.
///
/// # Note
///
/// Every pushed handle is written directly to its [`InstanceLayout`] address within the
/// [`InstanceEntity`] under construction, so handles of different kinds can be pushed in any
/// order.
#[derive(Debug)]
pub struct InstanceEntityBuilder {
    /// The [`InstanceEntity`] under construction.
    entity: UninitInstanceEntity,
    /// The [`InstanceLayout`] of the [`InstanceEntity`] under construction.
    layout: InstanceLayout,
    /// The exports of the [`InstanceEntity`] under construction.
    exports: Map<Box<str>, Extern>,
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
        Self {
            entity: UninitInstanceEntity::new(layout.len_handles()),
            layout,
            exports: Map::default(),
            len_memories: 0,
            len_globals: 0,
            len_tables: 0,
            len_funcs: 0,
            len_elems: 0,
            len_datas: 0,
        }
    }

    /// Pushes a new [`Extern`] under the given `name` to the [`InstanceEntity`] under construction.
    ///
    /// # Panics
    ///
    /// If the name has already been used by an already pushed [`Extern`].
    pub fn push_export(&mut self, name: &str, new_value: Extern) {
        if let Some(old_value) = self.exports.get(name) {
            panic!(
                "tried to register {new_value:?} for name {name} \
                but name is already used by {old_value:?}",
            )
        }
        self.exports.insert(name.into(), new_value);
    }

    /// Finishes constructing the [`InstanceEntity`].
    ///
    /// # Panics
    ///
    /// If not all handles of the [`InstanceLayout`] have been pushed.
    pub fn finish(self) -> Box<InstanceEntity> {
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
        // Safety: every group of the `layout` is full, so all handles have been written.
        unsafe {
            self.entity
                .assume_init(InstanceState::Initialized, self.exports, layout)
        }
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
                self.entity.write(u32::from(addr), entry);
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
                unsafe { self.entity.get(u32::from(addr)).as_typed_ref::<$handle>() }.handle()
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
