pub fn a(x: Result<u8, String>) -> Result<u8, String> {
    let v = x?;
    Ok(v)
}
