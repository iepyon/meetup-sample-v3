//! URL の補助関数

/// パーセントデコード（`+` は空白にしない。パス用）。結果が UTF-8 でなければ `None`
pub fn percent_decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let decoded = (bytes[i] == b'%')
            .then(|| raw.get(i + 1..i + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match decoded {
            Some(byte) => {
                out.push(byte);
                i += 3;
            }
            None => {
                out.push(bytes[i]);
                i += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

#[cfg(test)]
mod tests {
    use super::percent_decode;
    use meetup_test_macros::describe;

    describe!("パーセントデコード", {
        test!(
            "エンコードされた文字を戻し、不正な UTF-8 は拒否する",
            {
                assert_eq!(percent_decode("a%20b+c").as_deref(), Some("a b+c"));
                assert_eq!(percent_decode("%E3%81%82").as_deref(), Some("あ"));
                assert_eq!(percent_decode("100%").as_deref(), Some("100%"));
                assert_eq!(percent_decode("%FF"), None);
            }
        );
    });
}
