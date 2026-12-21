mod error;

pub use self::error::InstantiationError;
use super::{
    ConstExpr,
    InitDataSegment,
    Module,
    element::{ElementSegmentItems, ElementSegmentKind},
    export,
};
use crate::{
    AsContext,
    AsContextMut,
    ElementSegment,
    Engine,
    Error,
    Extern,
    ExternType,
    Func,
    Instance,
    InstanceEntity,
    InstanceEntityBuilder,
    Memory,
    Ref,
    Table,
    collections::Map,
    core::{CoreElementSegment, CoreGlobal, IndexType, RawRef, RawVal},
    engine::Inst,
    error::ErrorKind,
    errors::MemoryError,
    func::WasmFuncEntity,
    memory::DataSegment,
    module::init_expr::{ConstExprEvaluator, EvalContext},
    store::StoreInner,
};
use alloc::boxed::Box;

impl Module {
    /// Instantiates a new [`Instance`] from the given compiled [`Module`].
    ///
    /// Uses the given `context` to store the instance data to.
    /// The given `externals` are joined with the imports in the same order in which they occurred.
    ///
    /// # Note
    ///
    /// This is a very low-level API. For a more high-level API users should use the
    /// corresponding instantiation methods provided by the [`Linker`].
    ///
    /// # Errors
    ///
    /// If the given `externals` do not satisfy the required imports, e.g. if an externally
    /// provided [`Func`] has a different function signature than required by the module import.
    ///
    /// # Panics
    ///
    /// If the [`Engine`] of `self` and the [`Engine`] of `context` are not the same.
    ///
    /// [`Linker`]: struct.Linker.html
    /// [`Func`]: [`crate::Func`]
    pub(crate) fn instantiate<I>(
        &self,
        mut context: impl AsContextMut,
        externals: I,
    ) -> Result<Instance, Error>
    where
        I: IntoIterator<Item = Extern, IntoIter: ExactSizeIterator>,
    {
        let mut context = context.as_context_mut().store;
        assert!(
            Engine::same(self.engine(), context.engine()),
            "cannot instantiate a module compiled for a different engine than the store's"
        );
        if !context.can_create_more_instances(1) {
            return Err(Error::from(InstantiationError::TooManyInstances));
        }
        let handle = context.as_context_mut().store.inner.alloc_instance();
        let mut builder = InstanceEntityBuilder::new(*self.instance_layout());
        let mut evaluator = ConstExprEvaluator::default();

        self.extract_imports(&context, &mut builder, externals)?;
        self.extract_functions(&mut context, &mut builder, handle);
        self.extract_tables(&mut context, &mut builder)?;
        self.extract_memories(&mut context, &mut builder)?;
        self.extract_globals(&mut context, &mut builder, &mut evaluator);
        let exports = self.extract_exports(&builder);
        self.extract_element_segments(&mut context, &mut builder, &mut evaluator);
        self.extract_data_segments(&mut context, &mut builder);
        self.initialize_instance(&mut context, handle, builder, exports);
        self.initialize_table_elements(&mut context, handle, &mut evaluator)?;
        self.initialize_memory_data(&mut context, handle, &mut evaluator)?;
        self.start(&mut context, handle)?;
        Ok(handle)
    }

    /// Initializes the built-up Wasm module instance.
    ///
    /// # Note
    ///
    /// The instance must be initialized before applying active segments since those
    /// may store its functions into imported tables before failing.
    fn initialize_instance(
        &self,
        mut context: impl AsContextMut,
        handle: Instance,
        builder: InstanceEntityBuilder,
        exports: Map<Box<str>, Extern>,
    ) {
        context.as_context_mut().store.inner.initialize_instance(
            handle,
            builder.finish(exports),
            self.get_imports().len_funcs(),
        );
    }

    /// Executes the [`Instance`]'s `start` function if any.
    fn start(&self, mut store: impl AsContextMut, instance: Instance) -> Result<(), Error> {
        if let Some(start_index) = self.module_header().start {
            let ctx = InstanceContext::new(&store.as_context().store.inner, instance);
            let start_func = ctx.get_func(start_index.into_u32());
            start_func.call(store.as_context_mut(), &[], &mut [])?
        }
        Ok(())
    }

    /// Extract the Wasm imports from the module and zips them with the given external values.
    ///
    /// This also stores imported references into the [`Instance`] under construction.
    ///
    /// # Errors
    ///
    /// - If too few or too many external values are given for the required module imports.
    /// - If the zipped import and given external have mismatching types, e.g. on index `i`
    ///   the module requires a function import but on index `i` the externals provide a global
    ///   variable external value.
    /// - If the externally provided [`Table`], [`Memory`], [`Func`] or
    ///   [`Global`](crate::Global) has a type mismatch with the expected module import type.
    fn extract_imports<I>(
        &self,
        store: impl AsContext,
        builder: &mut InstanceEntityBuilder,
        externals: I,
    ) -> Result<(), InstantiationError>
    where
        I: IntoIterator<Item = Extern, IntoIter: ExactSizeIterator>,
    {
        let imports = self.imports();
        let externals = externals.into_iter();
        {
            let len_expected = imports.len();
            let len_actual = externals.len();
            if len_expected != len_actual {
                return Err(InstantiationError::mismatched_number_of_imports(
                    len_expected,
                    len_actual,
                ));
            }
        }
        for (import, external) in imports.zip(externals) {
            let import_name = import.import_name();
            match (import.ty(), external) {
                (ExternType::Func(expected_signature), Extern::Func(func)) => {
                    let actual_signature = &func.ty(&store);
                    if !actual_signature.matches(expected_signature) {
                        return Err(InstantiationError::func_type_mismatch(
                            import_name,
                            expected_signature,
                            actual_signature,
                        ));
                    }
                    builder.push_func(func);
                }
                (ExternType::Table(required), Extern::Table(table)) => {
                    let imported = &table.dynamic_ty(&store);
                    if !imported.is_subtype_of(required) {
                        return Err(InstantiationError::table_type_mismatch(
                            import_name,
                            required,
                            imported,
                        ));
                    }
                    builder.push_table(table);
                }
                (ExternType::Memory(required), Extern::Memory(memory)) => {
                    let imported = &memory.dynamic_ty(&store);
                    if !imported.is_subtype_of(required) {
                        return Err(InstantiationError::memory_type_mismatch(
                            import_name,
                            required,
                            imported,
                        ));
                    }
                    builder.push_memory(memory);
                }
                (ExternType::Global(required), Extern::Global(global)) => {
                    let imported = &global.ty(&store);
                    if imported != required {
                        return Err(InstantiationError::global_type_mismatch(
                            import_name,
                            required,
                            imported,
                        ));
                    }
                    builder.push_global(global);
                }
                (expected_import, actual_extern_val) => {
                    return Err(InstantiationError::import_type_mismatch(
                        import_name,
                        expected_import,
                        &actual_extern_val,
                    ));
                }
            }
        }
        Ok(())
    }

    /// Extracts the Wasm functions from the module and stores them into the [`Store`].
    ///
    /// This also stores [`Func`] references into the [`Instance`] under construction.
    ///
    /// [`Store`]: struct.Store.html
    /// [`Func`]: [`crate::Func`]
    fn extract_functions(
        &self,
        mut context: impl AsContextMut,
        builder: &mut InstanceEntityBuilder,
        handle: Instance,
    ) {
        // Note: this is the uninitialized placeholder entity of `handle`. Successful
        //       instantiation re-points the created functions to the real entity in
        //       `StoreInner::warmup_instance_funcs`.
        let instance = Inst::from(context.as_context().store.inner.resolve_instance(&handle));
        for (func_type, func_body) in self.internal_funcs() {
            let Some(func_entry) = self.engine().resolve_func(func_body) else {
                unreachable!("missing func entry at: {func_body:?}")
            };
            let wasm_func = WasmFuncEntity::new(func_type, func_body, func_entry, instance);
            let func = context
                .as_context_mut()
                .store
                .inner
                .alloc_func(wasm_func.into());
            builder.push_func(func);
        }
    }

    /// Extracts the Wasm tables from the module and stores them into the [`Store`].
    ///
    /// This also stores [`Table`] references into the [`Instance`] under construction.
    ///
    /// [`Store`]: struct.Store.html
    fn extract_tables(
        &self,
        mut context: impl AsContextMut,
        builder: &mut InstanceEntityBuilder,
    ) -> Result<(), InstantiationError> {
        let ctx = context.as_context_mut().store;
        // Imported tables already exist in the store and were counted when they were created.
        if !ctx.can_create_more_tables(self.internal_tables().len()) {
            return Err(InstantiationError::TooManyTables);
        }
        for table_type in self.internal_tables().copied() {
            let init = Ref::default_for_ty(table_type.element());
            let table =
                Table::new(context.as_context_mut(), table_type, init).map_err(|error| {
                    let error = match error.kind() {
                        ErrorKind::Table(error) => *error,
                        error => panic!("unexpected error: {error}"),
                    };
                    InstantiationError::FailedToInstantiateTable(error)
                })?;
            builder.push_table(table);
        }
        Ok(())
    }

    /// Extracts the Wasm linear memories from the module and stores them into the [`Store`].
    ///
    /// This also stores [`Memory`] references into the [`Instance`] under construction.
    ///
    /// [`Store`]: struct.Store.html
    fn extract_memories(
        &self,
        mut context: impl AsContextMut,
        builder: &mut InstanceEntityBuilder,
    ) -> Result<(), InstantiationError> {
        let ctx = context.as_context_mut().store;
        // Imported memories already exist in the store and were counted when they were created.
        if !ctx.can_create_more_memories(self.internal_memories().len()) {
            return Err(InstantiationError::TooManyMemories);
        }
        for memory_type in self.internal_memories().copied() {
            let memory = Memory::new(context.as_context_mut(), memory_type).map_err(|error| {
                let error = match error.kind() {
                    ErrorKind::Memory(error) => *error,
                    error => panic!("unexpected error: {error}"),
                };
                InstantiationError::FailedToInstantiateMemory(error)
            })?;
            builder.push_memory(memory);
        }
        Ok(())
    }

    /// Extracts the Wasm global variables from the module and stores them into the [`Store`].
    ///
    /// This also stores [`Global`](crate::Global) references into the [`Instance`] under construction.
    ///
    /// [`Store`]: struct.Store.html
    fn extract_globals(
        &self,
        mut context: impl AsContextMut,
        builder: &mut InstanceEntityBuilder,
        evaluator: &mut ConstExprEvaluator,
    ) {
        for (global_type, global_init) in self.internal_globals() {
            let ctx = InstanceBuilderContext::new(&context.as_context().store.inner, builder);
            let init_value = Self::eval_init_expr(&ctx, evaluator, global_init);
            let global = context
                .as_context_mut()
                .store
                .inner
                .alloc_global(CoreGlobal::new(init_value, *global_type));
            builder.push_global(global);
        }
    }
}

/// The [`EvalContext`] of an [`Instance`] under construction.
struct InstanceBuilderContext<'a, 'b> {
    store: &'a StoreInner,
    builder: &'b InstanceEntityBuilder,
}
impl<'a, 'b> InstanceBuilderContext<'a, 'b> {
    /// Creates a new [`InstanceBuilderContext`].
    pub fn new(store: &'a StoreInner, builder: &'b InstanceEntityBuilder) -> Self {
        Self { store, builder }
    }
}
impl EvalContext for InstanceBuilderContext<'_, '_> {
    fn get_global(&self, index: u32) -> Option<RawVal> {
        let global = self.builder.get_global(index);
        Some(self.store.resolve_global(&global).get().raw())
    }

    fn get_func(&self, index: u32) -> Option<RawRef> {
        self.builder.get_func(index).unwrap_raw(self.store)
    }
}

/// The [`EvalContext`] of an initialized [`Instance`].
struct InstanceContext<'a> {
    store: &'a StoreInner,
    instance: &'a InstanceEntity,
}

impl<'a> InstanceContext<'a> {
    /// Creates a new [`InstanceContext`] for `instance`.
    pub fn new(store: &'a StoreInner, instance: Instance) -> Self {
        let instance = store.resolve_instance(&instance);
        Self { store, instance }
    }

    /// Returns the [`Table`] at `index`.
    ///
    /// # Panics
    ///
    /// If there is no [`Table`] at `index`.
    pub fn get_table(&self, index: u32) -> Table {
        self.instance
            .layout()
            .table_addr(index)
            .and_then(|addr| self.instance.get_table(addr))
            .unwrap_or_else(|| panic!("missing `Table` at index: {index}"))
    }

    /// Returns the [`Memory`] at `index`.
    ///
    /// # Panics
    ///
    /// If there is no [`Memory`] at `index`.
    pub fn get_memory(&self, index: u32) -> Memory {
        self.instance
            .layout()
            .memory_addr(index)
            .and_then(|addr| self.instance.get_memory(addr))
            .unwrap_or_else(|| panic!("missing `Memory` at index: {index}"))
    }

    /// Returns the [`Func`] at `index`.
    ///
    /// # Panics
    ///
    /// If there is no [`Func`] at `index`.
    pub fn get_func(&self, index: u32) -> Func {
        self.instance
            .layout()
            .func_addr(index)
            .and_then(|addr| self.instance.get_func(addr))
            .unwrap_or_else(|| panic!("missing `Func` at index: {index}"))
    }
}

impl EvalContext for InstanceContext<'_> {
    fn get_global(&self, index: u32) -> Option<RawVal> {
        let addr = self.instance.layout().global_addr(index)?;
        let global = self.instance.get_global(addr)?;
        Some(self.store.resolve_global(&global).get().raw())
    }

    fn get_func(&self, index: u32) -> Option<RawRef> {
        let addr = self.instance.layout().func_addr(index)?;
        self.instance.get_func(addr)?.unwrap_raw(self.store)
    }
}

impl Module {
    /// Evaluates the given initializer expression within `ctx`.
    fn eval_init_expr(
        ctx: &dyn EvalContext,
        evaluator: &mut ConstExprEvaluator,
        init_expr: &ConstExpr,
    ) -> RawVal {
        evaluator
            .eval(init_expr, ctx)
            .unwrap_or_else(|| panic!("failed to evaluate init expr: {init_expr:?}"))
    }

    /// Evaluates the given offset expression of a memory or table with index type `index_ty`.
    fn eval_index_expr(
        ctx: &dyn EvalContext,
        evaluator: &mut ConstExprEvaluator,
        expr: &ConstExpr,
        index_ty: IndexType,
    ) -> u64 {
        let value = Self::eval_init_expr(ctx, evaluator, expr);
        match index_ty {
            IndexType::I32 => u64::from(u32::from(value)),
            IndexType::I64 => u64::from(value),
        }
    }

    /// Extracts the Wasm exports of the [`Module`] for the [`Instance`].
    fn extract_exports(&self, builder: &InstanceEntityBuilder) -> Map<Box<str>, Extern> {
        let mut exports = Map::default();
        for (field, idx) in &self.module_header().exports {
            let external = match idx {
                export::ExternIdx::Func(func_index) => {
                    let func_index = func_index.into_u32();
                    let func = builder.get_func(func_index);
                    Extern::Func(func)
                }
                export::ExternIdx::Table(table_index) => {
                    let table_index = table_index.into_u32();
                    let table = builder.get_table(table_index);
                    Extern::Table(table)
                }
                export::ExternIdx::Memory(memory_index) => {
                    let memory_index = memory_index.into_u32();
                    let memory = builder.get_memory(memory_index);
                    Extern::Memory(memory)
                }
                export::ExternIdx::Global(global_index) => {
                    let global_index = global_index.into_u32();
                    let global = builder.get_global(global_index);
                    Extern::Global(global)
                }
            };
            exports.insert(field.clone(), external);
        }
        exports
    }

    /// Extracts the Wasm element segments of the [`Module`] for the [`Instance`].
    fn extract_element_segments(
        &self,
        mut context: impl AsContextMut,
        builder: &mut InstanceEntityBuilder,
        evaluator: &mut ConstExprEvaluator,
    ) {
        for segment in &self.module_header().element_segments[..] {
            let items: Box<[RawRef]> = match segment.kind() {
                ElementSegmentKind::Passive => {
                    let ctx =
                        InstanceBuilderContext::new(&context.as_context().store.inner, builder);
                    Self::eval_element_items(&ctx, evaluator, segment.items())
                }
                // Note: active segments are evaluated, applied and dropped by
                //       `initialize_table_elements` after checking that they fit.
                ElementSegmentKind::Active(_) | ElementSegmentKind::Declared => Box::from([]),
            };
            let element = ElementSegment::new(context.as_context_mut(), segment.ty(), items);
            builder.push_element_segment(element);
        }
    }

    /// Evaluates the element segment `items` to their [`RawRef`] values.
    fn eval_element_items(
        ctx: &dyn EvalContext,
        evaluator: &mut ConstExprEvaluator,
        items: &ElementSegmentItems,
    ) -> Box<[RawRef]> {
        match items {
            ElementSegmentItems::Funcs(items) => items
                .iter()
                .map(|&func| {
                    ctx.get_func(func.into_u32()).unwrap_or_else(|| {
                        panic!("failed initialization of function item: {func:?}")
                    })
                })
                .collect(),
            ElementSegmentItems::Exprs(items) => items
                .iter()
                .map(|expr| {
                    evaluator
                        .eval(expr, ctx)
                        .map(RawRef::from)
                        .unwrap_or_else(|| {
                            panic!("failed initialization of constant expression: {expr:?}")
                        })
                })
                .collect(),
        }
    }

    /// Initializes the [`Instance`] tables with the Wasm element segments of the [`Module`].
    fn initialize_table_elements(
        &self,
        mut context: impl AsContextMut,
        instance: Instance,
        evaluator: &mut ConstExprEvaluator,
    ) -> Result<(), Error> {
        for segment in &self.module_header().element_segments[..] {
            if let ElementSegmentKind::Active(active) = segment.kind() {
                let ctx = InstanceContext::new(&context.as_context().store.inner, instance);
                let table = ctx.get_table(active.table_index().into_u32());
                let dst_index = Self::eval_index_expr(
                    &ctx,
                    evaluator,
                    active.offset(),
                    table.ty(&context).index_ty(),
                );
                // Note: This checks not only that the elements in the element segments properly
                //       fit into the table at the given offset but also that the element segment
                //       consists of at least 1 element member.
                let len_table = table.size(&context);
                let len_items = u32::try_from(segment.items().len())
                    .expect("element segments have at most 2^32 items");
                dst_index
                    .checked_add(u64::from(len_items))
                    .filter(|&max_index| max_index <= len_table)
                    .ok_or(InstantiationError::ElementSegmentDoesNotFit {
                        table,
                        table_index: dst_index,
                        len: len_items,
                    })?;
                let items = Self::eval_element_items(&ctx, evaluator, segment.items());
                let elem = CoreElementSegment::new(segment.ty(), items);
                let table = context
                    .as_context_mut()
                    .store
                    .inner
                    .resolve_table_mut(&table);
                table.init(elem.as_ref(), dst_index, 0, len_items, None)?;
            }
        }
        Ok(())
    }

    /// Extracts the Wasm data segments of the [`Module`] for the [`Instance`].
    fn extract_data_segments(
        &self,
        mut context: impl AsContextMut,
        builder: &mut InstanceEntityBuilder,
    ) {
        if self.instance_layout().len_datas() == 0 {
            // Note: data segments are only addressable with a `data_count` section, which
            //       `memory.init` and `data.drop` require. Without it no handles are needed.
            //       Active data segments are applied by `initialize_memory_data` regardless.
            return;
        }
        for segment in &self.inner.data_segments {
            let segment = match segment {
                InitDataSegment::Active { .. } => DataSegment::new_active(context.as_context_mut()),
                InitDataSegment::Passive { bytes } => {
                    DataSegment::new_passive(context.as_context_mut(), bytes.clone())
                }
            };
            builder.push_data_segment(segment);
        }
    }

    /// Initializes the [`Instance`] linear memories with the Wasm data segments of the [`Module`].
    fn initialize_memory_data(
        &self,
        mut context: impl AsContextMut,
        instance: Instance,
        evaluator: &mut ConstExprEvaluator,
    ) -> Result<(), Error> {
        for segment in &self.inner.data_segments {
            match segment {
                InitDataSegment::Active {
                    memory_index,
                    offset,
                    bytes,
                } => {
                    let ctx = InstanceContext::new(&context.as_context().store.inner, instance);
                    let memory = ctx.get_memory(memory_index.into_u32());
                    let offset = Self::eval_index_expr(
                        &ctx,
                        evaluator,
                        offset,
                        memory.ty(&context).index_ty(),
                    );
                    let Ok(offset) = usize::try_from(offset) else {
                        return Err(Error::from(MemoryError::OutOfBoundsAccess));
                    };
                    memory.write(context.as_context_mut(), offset, bytes)?;
                }
                InitDataSegment::Passive { .. } => {}
            }
        }
        Ok(())
    }
}
