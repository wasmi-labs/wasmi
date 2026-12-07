#[cfg(feature = "simd")]
use crate::Slot;
#[cfg(feature = "simd")]
use crate::core::simd::ImmLaneIdx;
use crate::{
    Address,
    BoundedSlotSpan,
    BranchOffset,
    Decode,
    Decoder,
    FuncType,
    GlobalAddr,
    MemoryAddr,
    Offset,
    Offset16,
    Reg,
    TableAddr,
    decode::DecodeError,
};

#[derive(Copy, Clone)]
pub struct UnaryOp<Result, Value> {
    pub result: Result,
    pub value: Value,
}

impl<R: Decode, V: Decode> Decode for UnaryOp<R, V> {
    const ENCODED_SIZE: usize = R::ENCODED_SIZE + V::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct BinaryOp<Res, Lhs, Rhs> {
    pub result: Res,
    pub lhs: Lhs,
    pub rhs: Rhs,
}

impl<Res, Lhs, Rhs> Decode for BinaryOp<Res, Lhs, Rhs>
where
    Res: Decode,
    Lhs: Decode,
    Rhs: Decode,
{
    const ENCODED_SIZE: usize = Res::ENCODED_SIZE + Lhs::ENCODED_SIZE + Rhs::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            lhs: Decode::decode(decoder)?,
            rhs: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
#[cfg(feature = "simd")]
pub struct TernaryOp<A, B, C> {
    pub result: Slot,
    pub a: A,
    pub b: B,
    pub c: C,
}

#[cfg(feature = "simd")]
impl<A, B, C> Decode for TernaryOp<A, B, C>
where
    A: Decode,
    B: Decode,
    C: Decode,
{
    const ENCODED_SIZE: usize =
        Slot::ENCODED_SIZE + A::ENCODED_SIZE + B::ENCODED_SIZE + C::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            a: Decode::decode(decoder)?,
            b: Decode::decode(decoder)?,
            c: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct CmpBranchOp<Lhs, Rhs> {
    pub offset: BranchOffset,
    pub lhs: Lhs,
    pub rhs: Rhs,
}

impl<Lhs, Rhs> Decode for CmpBranchOp<Lhs, Rhs>
where
    Lhs: Decode,
    Rhs: Decode,
{
    const ENCODED_SIZE: usize = BranchOffset::ENCODED_SIZE + Lhs::ENCODED_SIZE + Rhs::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            offset: Decode::decode(decoder)?,
            lhs: Decode::decode(decoder)?,
            rhs: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct BranchTableOp<Index, Values> {
    pub len_targets: u32,
    pub index: Index,
    pub values: Values,
}

impl<Index, Values> Decode for BranchTableOp<Index, Values>
where
    Index: Decode,
    Values: Decode,
{
    const ENCODED_SIZE: usize = u32::ENCODED_SIZE + Index::ENCODED_SIZE + Values::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            len_targets: Decode::decode(decoder)?,
            index: Decode::decode(decoder)?,
            values: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct SelectOp<Res, Cond, Tval, Fval> {
    pub result: Res,
    pub condition: Cond,
    pub true_val: Tval,
    pub false_val: Fval,
}

impl<Res, Cond, Tval, Fval> Decode for SelectOp<Res, Cond, Tval, Fval>
where
    Res: Decode,
    Cond: Decode,
    Tval: Decode,
    Fval: Decode,
{
    const ENCODED_SIZE: usize =
        Res::ENCODED_SIZE + Cond::ENCODED_SIZE + Tval::ENCODED_SIZE + Fval::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            condition: Decode::decode(decoder)?,
            true_val: Decode::decode(decoder)?,
            false_val: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct LoadOp<Res, Ptr> {
    pub result: Res,
    pub ptr: Ptr,
    pub offset: Offset,
    pub memory: MemoryAddr,
}

impl<Res, Ptr> Decode for LoadOp<Res, Ptr>
where
    Res: Decode,
    Ptr: Decode,
{
    const ENCODED_SIZE: usize =
        Res::ENCODED_SIZE + Ptr::ENCODED_SIZE + Offset::ENCODED_SIZE + MemoryAddr::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            ptr: Decode::decode(decoder)?,
            offset: Decode::decode(decoder)?,
            memory: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct LoadAtOp<Res> {
    pub result: Res,
    pub address: Address,
    pub memory: MemoryAddr,
}

impl<Res> Decode for LoadAtOp<Res>
where
    Res: Decode,
{
    const ENCODED_SIZE: usize =
        Res::ENCODED_SIZE + Address::ENCODED_SIZE + MemoryAddr::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            address: Decode::decode(decoder)?,
            memory: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct LoadOpMem0Offset16<Res, Ptr> {
    pub result: Res,
    pub ptr: Ptr,
    pub offset: Offset16,
}

impl<Res, Ptr> Decode for LoadOpMem0Offset16<Res, Ptr>
where
    Res: Decode,
    Ptr: Decode,
{
    const ENCODED_SIZE: usize = Res::ENCODED_SIZE + Ptr::ENCODED_SIZE + Offset16::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            ptr: Decode::decode(decoder)?,
            offset: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct StoreOp<Ptr, Val> {
    pub ptr: Ptr,
    pub offset: Offset,
    pub value: Val,
    pub memory: MemoryAddr,
}

impl<Ptr: Decode, Val: Decode> Decode for StoreOp<Ptr, Val> {
    const ENCODED_SIZE: usize =
        Ptr::ENCODED_SIZE + Offset::ENCODED_SIZE + Val::ENCODED_SIZE + MemoryAddr::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            ptr: Decode::decode(decoder)?,
            offset: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
            memory: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct StoreAtOp<T> {
    pub address: Address,
    pub value: T,
    pub memory: MemoryAddr,
}

impl<T: Decode> Decode for StoreAtOp<T> {
    const ENCODED_SIZE: usize = Address::ENCODED_SIZE + T::ENCODED_SIZE + MemoryAddr::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            address: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
            memory: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct StoreOpMem0Offset16<Ptr, Val> {
    pub ptr: Ptr,
    pub offset: Offset16,
    pub value: Val,
}

impl<Ptr: Decode, Val: Decode> Decode for StoreOpMem0Offset16<Ptr, Val> {
    const ENCODED_SIZE: usize = Ptr::ENCODED_SIZE + Offset16::ENCODED_SIZE + Val::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            ptr: Decode::decode(decoder)?,
            offset: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
#[cfg(feature = "simd")]
pub struct StoreLaneOp<Ptr, Val, LaneIdx> {
    pub ptr: Ptr,
    pub offset: Offset,
    pub value: Val,
    pub memory: MemoryAddr,
    pub lane: LaneIdx,
}

#[cfg(feature = "simd")]
impl<Ptr: Decode, Val: Decode, LaneIdx: Decode> Decode for StoreLaneOp<Ptr, Val, LaneIdx> {
    const ENCODED_SIZE: usize = Ptr::ENCODED_SIZE
        + Offset::ENCODED_SIZE
        + Val::ENCODED_SIZE
        + MemoryAddr::ENCODED_SIZE
        + LaneIdx::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            ptr: Decode::decode(decoder)?,
            offset: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
            memory: Decode::decode(decoder)?,
            lane: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
#[cfg(feature = "simd")]
pub struct StoreLaneOpMem0Offset16<Ptr, Val, LaneIdx> {
    pub ptr: Ptr,
    pub offset: Offset16,
    pub value: Val,
    pub lane: LaneIdx,
}

#[cfg(feature = "simd")]
impl<Ptr: Decode, Val: Decode, LaneIdx: Decode> Decode
    for StoreLaneOpMem0Offset16<Ptr, Val, LaneIdx>
{
    const ENCODED_SIZE: usize =
        Ptr::ENCODED_SIZE + Offset16::ENCODED_SIZE + Val::ENCODED_SIZE + LaneIdx::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            ptr: Decode::decode(decoder)?,
            offset: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
            lane: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct GlobalGet<T> {
    pub global: GlobalAddr,
    pub result: T,
}

impl<T: Decode> Decode for GlobalGet<T> {
    const ENCODED_SIZE: usize = GlobalAddr::ENCODED_SIZE + T::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            global: Decode::decode(decoder)?,
            result: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct GlobalSet<T> {
    pub global: GlobalAddr,
    pub value: T,
}

impl<T: Decode> Decode for GlobalSet<T> {
    const ENCODED_SIZE: usize = GlobalAddr::ENCODED_SIZE + T::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            global: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct TableGet<T> {
    pub result: Reg<i64>,
    pub index: T,
    pub table: TableAddr,
}

impl<T: Decode> Decode for TableGet<T> {
    const ENCODED_SIZE: usize =
        <Reg<i64>>::ENCODED_SIZE + T::ENCODED_SIZE + TableAddr::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            index: Decode::decode(decoder)?,
            table: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct TableSet<I, V> {
    pub table: TableAddr,
    pub index: I,
    pub value: V,
}

impl<I: Decode, V: Decode> Decode for TableSet<I, V> {
    const ENCODED_SIZE: usize = TableAddr::ENCODED_SIZE + I::ENCODED_SIZE + V::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            table: Decode::decode(decoder)?,
            index: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
pub struct CallIndirect<Table, Idx> {
    pub table: Table,
    pub func_type: FuncType,
    pub params: BoundedSlotSpan,
    pub index: Idx,
}

impl<Table: Decode, Idx: Decode> Decode for CallIndirect<Table, Idx> {
    const ENCODED_SIZE: usize = Table::ENCODED_SIZE
        + FuncType::ENCODED_SIZE
        + BoundedSlotSpan::ENCODED_SIZE
        + Idx::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            table: Decode::decode(decoder)?,
            func_type: Decode::decode(decoder)?,
            params: Decode::decode(decoder)?,
            index: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
#[cfg(feature = "simd")]
pub struct V128ExtractLaneOp<const N: u8, Res> {
    pub result: Res,
    pub value: Slot,
    pub lane: ImmLaneIdx<N>,
}

#[cfg(feature = "simd")]
impl<const N: u8, Res: Decode> Decode for V128ExtractLaneOp<N, Res> {
    const ENCODED_SIZE: usize =
        Res::ENCODED_SIZE + Slot::ENCODED_SIZE + <ImmLaneIdx<N>>::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
            lane: Decode::decode(decoder)?,
        })
    }
}

#[derive(Copy, Clone)]
#[cfg(feature = "simd")]
pub struct V128ReplaceLaneOp<V, const N: u8> {
    pub result: Slot,
    pub v128: Slot,
    pub value: V,
    pub lane: ImmLaneIdx<N>,
}

#[cfg(feature = "simd")]
impl<V: Decode, const N: u8> Decode for V128ReplaceLaneOp<V, N> {
    const ENCODED_SIZE: usize =
        Slot::ENCODED_SIZE + Slot::ENCODED_SIZE + V::ENCODED_SIZE + <ImmLaneIdx<N>>::ENCODED_SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            v128: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
            lane: Decode::decode(decoder)?,
        })
    }
}
