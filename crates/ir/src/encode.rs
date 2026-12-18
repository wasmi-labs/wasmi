#[cfg(feature = "simd")]
use crate::core::{V128, simd::ImmLaneIdx};
use crate::{
    Address,
    BlockFuel,
    BoundedSlotSpan,
    BranchOffset,
    BranchTableTarget,
    DataAddr,
    ElemAddr,
    FixedSlotSpan,
    FuncAddr,
    FuncType,
    GlobalAddr,
    InternalFunc,
    Local,
    MemoryAddr,
    Offset,
    Offset16,
    Op,
    OpCode,
    Reg,
    Slot,
    SlotAndReg,
    SlotSpan,
    Table0,
    TableAddr,
    Zero,
    core::{ShiftAmount, TrapCode},
    index::RawSlot,
    primitive::OffsetRepr,
};
use core::num::NonZero;

/// Types that can encode types that implement [`Encode`].
pub trait Encoder {
    /// Position of encoded items.
    type Pos: Copy;
    /// Errors that may be returned during encoding.
    type Error;

    /// Writes `bytes` to the encoder.
    ///
    /// # Errors
    ///
    /// If the encoder cannot encode more `bytes`.
    fn write_bytes(&mut self, bytes: &[u8]) -> Result<Self::Pos, Self::Error>;

    /// Encodes the [`OpCode`] to `self`.
    ///
    /// # Note
    /// This API allows the encoder to customize encoding of [`OpCode`], e.g. to
    /// allow for direct or indirect threading encodings where the [`OpCode`] is
    /// either encoded as function pointer or as `u16` value respectively.
    fn encode_op_code(&mut self, code: OpCode) -> Result<Self::Pos, Self::Error>;

    /// Registers an encoded [`BranchOffset`] to the encoder.
    ///
    /// This is required in order to update the branch offsets of
    /// branch operators once all forward branch offsets are known.
    ///
    /// # Errors
    ///
    /// If the encoder cannot register the `branch_offset`.
    fn branch_offset(
        &mut self,
        pos: Self::Pos,
        branch_offset: BranchOffset,
    ) -> Result<(), Self::Error>;

    /// Registers an encoded [`BlockFuel`] to the encoder.
    ///
    /// This is required in order to update the consumed fuel of
    /// [`Op::ConsumeFuel`] operators during translation.
    ///
    /// # Errors
    ///
    /// If the encoder cannot register the `block_fuel`.
    fn block_fuel(&mut self, pos: Self::Pos, block_fuel: BlockFuel) -> Result<(), Self::Error>;
}

/// Types that can be encoded by types that implement [`Encoder`].
pub trait Encode {
    /// Maximum total bytes written directly through [`Encoder::write_bytes`].
    ///
    /// Excludes bytes written by [`Encoder::encode_op_code`].
    const MAX_SIZE: usize;

    /// Maximum number of calls to [`Encoder::encode_op_code`].
    const MAX_OP_CODES: usize;

    /// Encode `self` to `encoder` and return its position within the `encoder`.
    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder;
}

impl Encode for OpCode {
    const MAX_SIZE: usize = 0;
    const MAX_OP_CODES: usize = 1;

    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        encoder.encode_op_code(*self)
    }
}

impl Encode for BranchOffset {
    const MAX_SIZE: usize = i32::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        let pos = i32::from(*self).encode(encoder)?;
        encoder.branch_offset(pos, *self)?;
        Ok(pos)
    }
}

impl Encode for BlockFuel {
    const MAX_SIZE: usize = u64::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        let pos = u64::from(*self).encode(encoder)?;
        encoder.block_fuel(pos, *self)?;
        Ok(pos)
    }
}

impl Encode for BoundedSlotSpan {
    const MAX_SIZE: usize = <(SlotSpan, u16)>::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
        (self.span(), self.len()).encode(encoder)
    }
}

impl<const N: u16> Encode for FixedSlotSpan<N> {
    const MAX_SIZE: usize = SlotSpan::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
        self.span().encode(encoder)
    }
}

impl Encode for BranchTableTarget {
    const MAX_SIZE: usize = <(SlotSpan, BranchOffset)>::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
        (self.results, self.offset).encode(encoder)
    }
}

macro_rules! impl_encode_for_primitive {
    ( $($ty:ty),* $(,)? ) => {
        $(
            impl Encode for $ty {
                const MAX_SIZE: usize = Self::MIN.to_ne_bytes().len();
                const MAX_OP_CODES: usize = 0;

                fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
                    encoder.write_bytes(&self.to_ne_bytes())
                }
            }
        )*
    };
}
impl_encode_for_primitive!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64
);

impl Encode for RawSlot {
    const MAX_SIZE: usize = Self(0).0.to_ne_bytes().len();
    const MAX_OP_CODES: usize = 0;

    #[inline]
    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
        self.0.encode(encoder)
    }
}

impl Encode for Slot {
    const MAX_SIZE: usize = RawSlot::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    #[inline]
    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
        self.0.encode(encoder)
    }
}

macro_rules! impl_encode_using {
    ( $($ty:ty as $prim:ty = $e:expr),* $(,)? ) => {
        $(
            impl Encode for $ty {
                const MAX_SIZE: usize = <$prim>::MAX_SIZE;
                const MAX_OP_CODES: usize = <$prim>::MAX_OP_CODES;

                fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
                    let conv = |value: &Self| -> $prim { $e(*value) };
                    conv(self).encode(encoder)
                }
            }
        )*
    };
}
impl_encode_using! {
    bool as u8 = Into::into,
    Offset16 as u16 = |o: Offset16| o.0,
    Offset as OffsetRepr = |o: Offset| o.0,
    Address as u64 = Into::into,
    FuncType as u32 = Into::into,
    InternalFunc as usize = Into::into,
    FuncAddr as u32 = Into::into,
    GlobalAddr as u32 = Into::into,
    MemoryAddr as u16 = Into::into,
    TableAddr as u32 = Into::into,
    DataAddr as u32 = Into::into,
    ElemAddr as u32 = Into::into,
    ShiftAmount as u8 = Into::into,
    SlotSpan as Slot = SlotSpan::head,
    NonZero<i32> as i32 = NonZero::get,
    NonZero<i64> as i64 = NonZero::get,
    NonZero<u32> as u32 = NonZero::get,
    NonZero<u64> as u64 = NonZero::get,
    TrapCode as u8 = |code: TrapCode| -> u8 { code as _ },
}
#[cfg(feature = "simd")]
impl_encode_using! {
    V128 as u128 = |v128: V128| -> u128 { v128.as_u128() },
}

#[cfg(feature = "simd")]
impl<const N: u8> Encode for ImmLaneIdx<N> {
    const MAX_SIZE: usize = u8::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        u8::from(*self).encode(encoder)
    }
}

macro_rules! for_tuple {
    ( $mac:ident ) => {
        $mac! { T0 }
        $mac! { T0, T1 }
        $mac! { T0, T1, T2 }
        $mac! { T0, T1, T2, T3 }
        $mac! { T0, T1, T2, T3, T4 }
        $mac! { T0, T1, T2, T3, T4, T5 }
        $mac! { T0, T1, T2, T3, T4, T5, T6 }
    };
}
macro_rules! impl_encode_for_tuple {
    ( $t0:ident $(, $t:ident)* $(,)? ) => {
        impl<$t0: Encode $(, $t: Encode)*> Encode for ($t0, $($t,)*) {
            const MAX_SIZE: usize = $t0::MAX_SIZE $(+ $t::MAX_SIZE)*;
            const MAX_OP_CODES: usize = $t0::MAX_OP_CODES $(+ $t::MAX_OP_CODES)*;

            #[inline(always)]
            fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
                #[allow(non_snake_case)]
                let ($t0, $($t,)*) = self;
                let pos = $t0.encode(encoder)?;
                $( $t.encode(encoder)?; )*
                Ok(pos)
            }
        }
    };
}
for_tuple!(impl_encode_for_tuple);

impl<T: Encode> Encode for &'_ T {
    const MAX_SIZE: usize = T::MAX_SIZE;
    const MAX_OP_CODES: usize = T::MAX_OP_CODES;

    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
        <T as Encode>::encode(*self, encoder)
    }
}

impl<const N: usize, T: Encode> Encode for [T; N] {
    const MAX_SIZE: usize = T::MAX_SIZE * N;
    const MAX_OP_CODES: usize = T::MAX_OP_CODES * N;

    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {
        let Some((first, rest)) = self.split_first() else {
            panic!("cannot encode zero-sized arrays")
        };
        let pos = first.encode(encoder)?;
        for item in rest {
            item.encode(encoder)?;
        }
        Ok(pos)
    }
}

impl<const N: u16> Encode for Local<N> {
    const MAX_SIZE: usize = 0;
    const MAX_OP_CODES: usize = 0;

    #[inline]
    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        encoder.write_bytes(&[])
    }
}

impl Encode for Zero {
    const MAX_SIZE: usize = 0;
    const MAX_OP_CODES: usize = 0;

    #[inline]
    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        encoder.write_bytes(&[])
    }
}

impl Encode for Table0 {
    const MAX_SIZE: usize = 0;
    const MAX_OP_CODES: usize = 0;

    #[inline]
    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        encoder.write_bytes(&[])
    }
}

impl<T> Encode for SlotAndReg<T> {
    const MAX_SIZE: usize = Slot::MAX_SIZE + Reg::<T>::MAX_SIZE;
    const MAX_OP_CODES: usize = 0;

    #[inline]
    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        let pos = self.slot.encode(encoder)?;
        self.reg.encode(encoder)?;
        Ok(pos)
    }
}

include!(concat!(env!("OUT_DIR"), "/encode.rs"));

impl<T> Encode for Reg<T> {
    const MAX_SIZE: usize = 0;
    const MAX_OP_CODES: usize = 0;

    #[inline]
    fn encode<E>(&self, encoder: &mut E) -> Result<E::Pos, E::Error>
    where
        E: Encoder,
    {
        encoder.write_bytes(&[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::{Decode, DecodeError, Decoder};
    use core::convert::Infallible;

    #[derive(Default)]
    pub(super) struct CountingEncoder {
        pub(super) bytes: usize,
        pub(super) op_codes: usize,
    }

    impl Encoder for CountingEncoder {
        type Pos = ();
        type Error = Infallible;

        fn write_bytes(&mut self, bytes: &[u8]) -> Result<(), Infallible> {
            self.bytes += bytes.len();
            Ok(())
        }

        fn encode_op_code(&mut self, _: OpCode) -> Result<(), Infallible> {
            self.op_codes += 1;
            Ok(())
        }

        fn branch_offset(&mut self, _: (), _: BranchOffset) -> Result<(), Infallible> {
            Ok(())
        }

        fn block_fuel(&mut self, _: (), _: BlockFuel) -> Result<(), Infallible> {
            Ok(())
        }
    }

    pub(super) fn sample_operand<T: Decode>() -> T {
        struct One;

        impl Decoder for One {
            fn read_bytes(&mut self, buffer: &mut [u8]) -> Result<(), DecodeError> {
                // A zero pattern would not decode for NonZero operands.
                buffer.fill(0);
                let low_byte = if cfg!(target_endian = "little") {
                    buffer.first_mut()
                } else {
                    buffer.last_mut()
                };
                if let Some(byte) = low_byte {
                    *byte = 1;
                }
                Ok(())
            }
        }

        T::decode(&mut One).unwrap()
    }

    #[test]
    fn operator_encoding_bounds() {
        let mut max = 0;
        check_operator_encodings(|op| {
            let code = u16::from(op.code());
            let mut encoder = CountingEncoder::default();
            op.encode(&mut encoder).unwrap();
            assert!(encoder.bytes <= Op::MAX_SIZE, "opcode {code}");
            assert_eq!(encoder.op_codes, Op::MAX_OP_CODES, "opcode {code}");
            max = max.max(encoder.bytes);
        });
        assert_eq!(max, Op::MAX_SIZE);
    }

    #[test]
    fn bounds_for_references_and_sequences() {
        fn check<T: Encode>(item: T) {
            let mut encoder = CountingEncoder::default();
            item.encode(&mut encoder).unwrap();
            assert_eq!(encoder.bytes, T::MAX_SIZE);
            assert_eq!(encoder.op_codes, T::MAX_OP_CODES);
        }

        let item = (u128::MAX, Op::r#return().code());
        check([&item; 2]);
    }
}
