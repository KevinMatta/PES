use crate::error::AppError;

/// Builds a greeting for `name`.
///
/// # Errors
/// `InvalidInput` when `name` is blank.
pub fn run(name: &str, shout: bool) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::InvalidInput("name must not be blank".to_owned()));
    }
    let greeting = format!("Hello, {name}!");
    Ok(if shout {
        greeting.to_uppercase()
    } else {
        greeting
    })
}
