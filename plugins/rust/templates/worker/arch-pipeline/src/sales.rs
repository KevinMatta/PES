//! Example domain: sales rows `region,amount_cents`. Pure transforms, no I/O.

use std::collections::BTreeMap;

use crate::stage::{Stage, StageError};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sale {
    pub region: String,
    pub cents: i64,
}

/// Parses `region,amount_cents`.
#[derive(Debug, Clone, Copy)]
pub struct ParseSale;

impl Stage for ParseSale {
    type In = String;
    type Out = Sale;

    fn apply(&self, line: String) -> Result<Sale, StageError> {
        let mut fields = line.split(',');
        let (Some(region), Some(amount), None) = (fields.next(), fields.next(), fields.next())
        else {
            return Err(StageError::new("parse", "expected `region,amount_cents`"));
        };
        let amount = amount.trim();
        let cents = amount.parse::<i64>().map_err(|error| {
            StageError::new("parse", format!("invalid amount `{amount}`: {error}"))
        })?;
        Ok(Sale {
            region: region.to_owned(),
            cents,
        })
    }
}

/// Lowercases and trims the region; rejects blank regions and negative amounts.
#[derive(Debug, Clone, Copy)]
pub struct NormalizeSale;

impl Stage for NormalizeSale {
    type In = Sale;
    type Out = Sale;

    fn apply(&self, sale: Sale) -> Result<Sale, StageError> {
        let region = sale.region.trim().to_lowercase();
        if region.is_empty() {
            return Err(StageError::new("normalize", "region must not be blank"));
        }
        if sale.cents < 0 {
            return Err(StageError::new("normalize", "amount must not be negative"));
        }
        Ok(Sale {
            region,
            cents: sale.cents,
        })
    }
}

/// The full pipeline from a raw line to a clean sale.
#[must_use]
pub fn pipeline() -> impl Stage<In = String, Out = Sale> {
    ParseSale.then(NormalizeSale)
}

/// Sums the amounts per region, sorted by region.
#[must_use]
pub fn totals(sales: &[Sale]) -> BTreeMap<String, i128> {
    let mut totals = BTreeMap::new();
    for sale in sales {
        *totals.entry(sale.region.clone()).or_insert(0) += i128::from(sale.cents);
    }
    totals
}
