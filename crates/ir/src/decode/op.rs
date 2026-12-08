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
    const SIZE: usize = R::SIZE + V::SIZE;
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
    const SIZE: usize = Res::SIZE + Lhs::SIZE + Rhs::SIZE;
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
    const SIZE: usize = Slot::SIZE + A::SIZE + B::SIZE + C::SIZE;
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
    const SIZE: usize = BranchOffset::SIZE + Lhs::SIZE + Rhs::SIZE;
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
    const SIZE: usize = u32::SIZE + Index::SIZE + Values::SIZE;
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
    const SIZE: usize = Res::SIZE + Cond::SIZE + Tval::SIZE + Fval::SIZE;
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
    const SIZE: usize = Res::SIZE + Ptr::SIZE + Offset::SIZE + MemoryAddr::SIZE;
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
    const SIZE: usize = Res::SIZE + Address::SIZE + MemoryAddr::SIZE;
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
    const SIZE: usize = Res::SIZE + Ptr::SIZE + Offset16::SIZE;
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
    const SIZE: usize = Ptr::SIZE + Offset::SIZE + Val::SIZE + MemoryAddr::SIZE;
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
    const SIZE: usize = Address::SIZE + T::SIZE + MemoryAddr::SIZE;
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
    const SIZE: usize = Ptr::SIZE + Offset16::SIZE + Val::SIZE;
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
    const SIZE: usize = Ptr::SIZE + Offset::SIZE + Val::SIZE + MemoryAddr::SIZE + LaneIdx::SIZE;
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
    const SIZE: usize = Ptr::SIZE + Offset16::SIZE + Val::SIZE + LaneIdx::SIZE;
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
    const SIZE: usize = GlobalAddr::SIZE + T::SIZE;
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
    const SIZE: usize = GlobalAddr::SIZE + T::SIZE;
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
    const SIZE: usize = <Reg<i64>>::SIZE + T::SIZE + TableAddr::SIZE;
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
    const SIZE: usize = TableAddr::SIZE + I::SIZE + V::SIZE;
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
    const SIZE: usize = Table::SIZE + FuncType::SIZE + BoundedSlotSpan::SIZE + Idx::SIZE;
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
    const SIZE: usize = Res::SIZE + Slot::SIZE + <ImmLaneIdx<N>>::SIZE;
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
    const SIZE: usize = Slot::SIZE + Slot::SIZE + V::SIZE + <ImmLaneIdx<N>>::SIZE;
    fn decode<D: Decoder>(decoder: &mut D) -> Result<Self, DecodeError> {
        Ok(Self {
            result: Decode::decode(decoder)?,
            v128: Decode::decode(decoder)?,
            value: Decode::decode(decoder)?,
            lane: Decode::decode(decoder)?,
        })
    }
}
