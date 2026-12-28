// money.rs
use rust_decimal::Decimal;

/// Переводит Decimal -> центы (i64). 2 знака после запятой.
pub fn to_minor(d: Decimal) -> Result<i64, String> {
    let scaled = d * Decimal::from(100);
    if scaled.fract() != Decimal::ZERO {
        return Err("amount has more than 2 decimal places".into());
    }
    i64::try_from(scaled).map_err(|_| "amount overflow".into())
}
/*
pub fn from_minor(minor: i64) -> Decimal {
    Decimal::from(minor) / Decimal::from(100)
}
    */