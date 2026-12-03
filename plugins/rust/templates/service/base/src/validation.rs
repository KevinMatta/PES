//! Input validation: raw request values in, domain values or a list of field errors out.

use serde::Serialize;

use crate::domain::NewItem;

pub const MAX_NAME_LEN: usize = 80;
pub const MAX_QUANTITY: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldError {
    pub field: &'static str,
    pub message: String,
}

impl FieldError {
    fn new(field: &'static str, message: impl Into<String>) -> Self {
        Self {
            field,
            message: message.into(),
        }
    }
}

/// Validates a create-item request.
///
/// # Errors
/// Returns every violated rule, not only the first one.
pub fn validate(name: &str, quantity: i64) -> Result<NewItem, Vec<FieldError>> {
    let mut errors = Vec::new();
    let name = name.trim();
    if name.is_empty() {
        errors.push(FieldError::new("name", "must not be blank"));
    } else if name.chars().count() > MAX_NAME_LEN {
        errors.push(FieldError::new(
            "name",
            format!("must have at most {MAX_NAME_LEN} characters"),
        ));
    }
    let quantity = u32::try_from(quantity)
        .ok()
        .filter(|q| (1..=MAX_QUANTITY).contains(q));
    if quantity.is_none() {
        errors.push(FieldError::new(
            "quantity",
            format!("must be between 1 and {MAX_QUANTITY}"),
        ));
    }
    match quantity {
        Some(quantity) if errors.is_empty() => Ok(NewItem {
            name: name.to_owned(),
            quantity,
        }),
        _ => Err(errors),
    }
}
