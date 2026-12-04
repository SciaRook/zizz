fn banner() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

fn main() {
    let banner_text = banner();
    println!("{banner_text}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_is_name_space_version() {
        assert_eq!(
            banner(),
            format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
        );
    }
}
