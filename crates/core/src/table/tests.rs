use crate::{RefType, TableType};

fn table_type(element: RefType, minimum: u32, maximum: impl Into<Option<u32>>) -> TableType {
    TableType::new(element, minimum, maximum.into()).unwrap()
}

#[test]
fn table_type_min_above_max_is_err() {
    assert!(TableType::new(RefType::Func, 2, Some(1)).is_err());
    assert!(TableType::new64(RefType::Func, 2, Some(1)).is_err());
    assert!(TableType::new(RefType::Func, 1, Some(1)).is_ok());
    assert!(TableType::new64(RefType::Func, 1, None).is_ok());
}

#[test]
fn subtyping_works() {
    assert!(!table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Extern, 0, 1)));
    assert!(table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Func, 0, 1)));
    assert!(table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Func, 0, 2)));
    assert!(!table_type(RefType::Func, 0, 2).is_subtype_of(&table_type(RefType::Func, 0, 1)));
    assert!(table_type(RefType::Func, 2, None).is_subtype_of(&table_type(RefType::Func, 1, None)));
    assert!(table_type(RefType::Func, 0, None).is_subtype_of(&table_type(RefType::Func, 0, None)));
    assert!(table_type(RefType::Func, 0, 1).is_subtype_of(&table_type(RefType::Func, 0, None)));
    assert!(!table_type(RefType::Func, 0, None).is_subtype_of(&table_type(RefType::Func, 0, 1)));
}
