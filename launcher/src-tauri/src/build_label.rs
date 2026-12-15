/// "Guinness v0.4.0-beta.6" plus the short commit and the build date from
/// `WHISKEY_BUILD_ID` (`<12 hex>-<yyyymmddhhmmss>`, or `dev`).

pub fn banner() -> String {
    let detail = detail(env!("WHISKEY_BUILD_ID"));
    if detail.is_empty() {
        "Guinness v0.4.0-beta.6".to_owned()
    } else {
        format!("Guinness v0.4.0-beta.6 {detail}")
    }
}

fn detail(id: &str) -> String {
    let id = id.trim().trim_start_matches("WHISKEY-BUILD-ID:").trim_end_matches(';');
    if id.is_empty() || id == "dev" {
        return "dev".to_owned();
    }
    let (hash, stamp) = id.split_once('-').unwrap_or((id, ""));
    let hash: String = hash.chars().take(7).collect();
    if stamp.len() >= 8 && stamp.as_bytes().iter().take(8).all(|b| b.is_ascii_digit()) {
        format!("{hash} {}-{}-{}", &stamp[6..8], &stamp[4..6], &stamp[0..4])
    } else {
        hash
    }
}

#[cfg(test)]
mod tests {
    use super::detail;

    #[test]
    fn label_uses_seven_hash_chars_and_a_day_first_date() {
        assert_eq!(detail("0e2734b42b42-20261213222030"), "0e2734b 13-12-2026");
        assert_eq!(detail("dev"), "dev");
    }
}
