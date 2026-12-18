use crate::build::{
    display::{
        Indent,
        ident::DisplayIdent,
        utils::{DisplayConcat, DisplaySequence},
    },
    ident::SnakeCase,
    isa::Isa,
    op::{
        BinaryOp,
        BranchTableOp,
        CallIndirectOp,
        CmpBranchOp,
        Field,
        GenericOp,
        GlobalGetOp,
        GlobalSetOp,
        LoadOp,
        ReplaceLaneOp,
        SelectOp,
        StoreOp,
        TableGetOp,
        TableSetOp,
        TernaryOp,
        UnaryOp,
        V128ExtractLaneOp,
    },
};
use core::fmt::{self, Display};

#[derive(Copy, Clone)]
enum Item {
    MatchArm,
    Size,
    Sample,
}

pub struct DisplayEncode<T> {
    pub value: T,
    indent: Indent,
    item: Item,
}

impl<T> DisplayEncode<T> {
    pub fn new(value: T, indent: Indent) -> Self {
        Self {
            value,
            indent,
            item: Item::MatchArm,
        }
    }

    pub fn map<V>(&self, value: V) -> DisplayEncode<V> {
        DisplayEncode {
            value,
            indent: self.indent,
            item: self.item,
        }
    }
}

impl<'a, T> DisplayEncode<&'a T> {
    fn display_encode(&self, f: &mut fmt::Formatter, fields: &[Option<Field>]) -> fmt::Result
    where
        DisplayIdent<&'a T>: Display,
    {
        let indent = self.indent;
        let camel_ident = DisplayIdent::camel(self.value);
        let fields = fields.iter().flatten();
        match self.item {
            Item::MatchArm => {
                let match_params =
                    DisplaySequence::new(", ", fields.map(|field| SnakeCase(field.ident)));
                write!(
                    f,
                    "\
                    {indent}Self::{camel_ident} {{ {match_params} }} => {{\n\
                    {indent}    (OpCode::{camel_ident}, {match_params}).encode(encoder)\n\
                    {indent}}}\n"
                )
            }
            Item::Size => {
                let types =
                    DisplaySequence::new("", fields.map(|field| DisplayConcat((field.ty, ", "))));
                writeln!(f, "{indent}<(OpCode, {types})>::MAX_SIZE,")
            }
            Item::Sample => {
                let operands = DisplaySequence::new(
                    ", ",
                    fields.map(|field| {
                        DisplayConcat((SnakeCase(field.ident), ": tests::sample_operand()"))
                    }),
                );
                writeln!(f, "{indent}check(Op::{camel_ident} {{ {operands} }});")
            }
        }
    }
}

impl Display for DisplayEncode<&'_ Isa> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let indent = self.indent;
        let display_items = |item, indent| {
            DisplaySequence::new(
                "",
                self.value.ops.iter().map(move |op| DisplayEncode {
                    value: op,
                    indent,
                    item,
                }),
            )
        };
        let arms = display_items(Item::MatchArm, indent.inc_by(3));
        let sizes = display_items(Item::Size, indent.inc_by(3));
        let samples = display_items(Item::Sample, indent.inc());
        write!(
            f,
            "\
            {indent}impl Encode for Op {{\n\
            {indent}    const MAX_SIZE: usize = {{\n\
            {indent}        let mut sizes: &[usize] = &[\n\
                                    {sizes}\
            {indent}        ];\n\
            {indent}        let mut max = 0;\n\
            {indent}        while let [size, rest @ ..] = sizes {{\n\
            {indent}            if *size > max {{\n\
            {indent}                max = *size;\n\
            {indent}            }}\n\
            {indent}            sizes = rest;\n\
            {indent}        }}\n\
            {indent}        max\n\
            {indent}    }};\n\
            {indent}    // Every operator writes one opcode before its operands.\n\
            {indent}    const MAX_OP_CODES: usize = 1;\n\
            \n\
            {indent}    fn encode<E: Encoder>(&self, encoder: &mut E) -> Result<E::Pos, E::Error> {{\n\
            {indent}        match self {{\n\
                                {arms}\n\
            {indent}        }}\n\
            {indent}    }}\n\
            {indent}}}\n\
            \n\
            {indent}#[cfg(test)]\n\
            {indent}fn check_operator_encodings(mut check: impl FnMut(Op)) {{\n\
                        {samples}\
            {indent}}}\n\
        "
        )
    }
}

macro_rules! impl_display_encode {
    ( $($ty:ty),* $(,)? ) => {
        $(
            impl Display for DisplayEncode<&'_ $ty> {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    let fields = self.value.fields().map(Option::from);
                    self.display_encode(f, &fields)
                }
            }
        )*
    };
}
impl_display_encode! {
    UnaryOp,
    BinaryOp,
    TernaryOp,
    CmpBranchOp,
    CallIndirectOp,
    BranchTableOp,
    SelectOp,
    LoadOp,
    GlobalGetOp,
    GlobalSetOp,
    StoreOp,
    TableGetOp,
    TableSetOp,
    ReplaceLaneOp,
    V128ExtractLaneOp,
}

impl<const N: usize> Display for DisplayEncode<&'_ GenericOp<N>> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let fields = self.value.fields.map(Option::from);
        self.display_encode(f, &fields)
    }
}
