use crate::{
    Error,
    engine::{WasmTranslator, code_map::CompiledFuncEntry},
};
use wasmparser::{BinaryReader, FunctionBody};

/// Translates Wasm bytecode into Wasmi bytecode for a single Wasm function.
pub struct FuncTranslationDriver<'parser, T> {
    /// The function body that shall be translated.
    func_body: FunctionBody<'parser>,
    /// The bytes that make up the entirety of the function body.
    bytes: &'parser [u8],
    /// The underlying translator used for the translation (and validation) process.
    translator: T,
}

impl<'parser, T> FuncTranslationDriver<'parser, T>
where
    T: WasmTranslator<'parser>,
{
    /// Creates a new Wasm to Wasmi bytecode function translator.
    pub fn new(
        offset: impl Into<Option<u64>>,
        bytes: &'parser [u8],
        translator: T,
    ) -> Result<Self, Error> {
        let offset = offset.into().unwrap_or(0);
        let reader = cfg_select! {
            feature = "validate" => {
                BinaryReader::new_features(bytes, offset, translator.features())
            }
            _ => BinaryReader::new(bytes, offset),
        };
        let func_body = FunctionBody::new(reader);
        Ok(Self {
            func_body,
            bytes,
            translator,
        })
    }

    /// Starts translation of the Wasm stream into Wasmi bytecode.
    pub fn translate(
        mut self,
        finalize: impl FnOnce(CompiledFuncEntry),
    ) -> Result<T::Allocations, Error> {
        if self.translator.setup(self.bytes)? || T::SETUP_ONLY {
            let allocations = self.translator.finish(finalize)?;
            return Ok(allocations);
        }
        let reader = self.translate_locals()?;
        let offset = self.translate_operators(reader)?;
        let allocations = self.finish(offset, finalize)?;
        Ok(allocations)
    }

    /// Finishes construction of the function and returns its reusable allocations.
    fn finish(
        mut self,
        offset: u64,
        finalize: impl FnOnce(CompiledFuncEntry),
    ) -> Result<T::Allocations, Error> {
        self.translator.update_pos(offset);
        self.translator.finish(finalize)
    }

    /// Translates local variables of the Wasm function.
    ///
    /// Returns the reader positioned at the first Wasm operator.
    fn translate_locals(&mut self) -> Result<BinaryReader<'parser>, Error> {
        let mut reader = self.func_body.get_locals_reader()?;
        let len_locals = reader.get_count();
        for _ in 0..len_locals {
            let offset = reader.original_position();
            let (amount, value_type) = reader.read()?;
            self.translator.update_pos(offset);
            self.translator.translate_locals(amount, value_type)?;
        }
        self.translator.finish_translate_locals()?;
        Ok(reader.get_binary_reader())
    }

    /// Translates the Wasm operators of the Wasm function.
    ///
    /// Returns the offset of the `End` Wasm operator.
    fn translate_operators(&mut self, mut reader: BinaryReader<'parser>) -> Result<u64, Error> {
        // Note: the reader checks the control frames of the translator's `FrameStack`.
        while !reader.eof() {
            let pos = reader.original_position();
            self.translator.update_pos(pos);
            reader.visit_operator(&mut self.translator)??;
        }
        reader.finish_expression(&self.translator)?;
        Ok(reader.original_position())
    }
}
