use crate::error::AppError;

/// Adds all values.
///
/// # Errors
/// `Overflow` when the total does not fit in an `i64`.
pub fn run(values: &[i64]) -> Result<String, AppError> {
    let total = values
        .iter()
        .try_fold(0_i64, |acc, value| acc.checked_add(*value))
        .ok_or(AppError::Overflow)?;
    Ok(total.to_string())
}
