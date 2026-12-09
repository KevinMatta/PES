pub fn double(x: u8) -> u8 {
    x.saturating_mul(2)
}

#[cfg(test)]
mod tests {
    #[test]
    fn doubles() {
        assert_eq!("2".parse::<u8>().unwrap(), super::double(1));
    }
}
