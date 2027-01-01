/// Percent-encodes everything except the unreserved characters in RFC 3986.
pub(crate) fn encode_percent(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                encoded.push(byte as char)
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::decode::decode_percent;
    use p_test::p_test;

    #[p_test(
        ("hello.txt", "hello.txt"),
        ("a-b_c~d.txt", "a-b_c~d.txt"),
        ("hello world", "hello%20world"),
        ("a#b", "a%23b"),
        ("a?b", "a%3Fb"),
        ("100%", "100%25"),
        ("a%20b", "a%2520b"),
        ("a/b", "a%2Fb"),
        ("<b>&\"'", "%3Cb%3E%26%22%27"),
        ("아마존", "%EC%95%84%EB%A7%88%EC%A1%B4"),
    )]
    fn test_encode(input: &str, encoded: &str) {
        assert_eq!(encode_percent(input), encoded);
    }

    #[p_test(
        ("hello world"),
        ("a#b?c%20d"),
        ("<b>&\"'"),
        ("아마존"),
    )]
    fn test_decode_encoded(input: &str) {
        assert_eq!(
            decode_percent(&encode_percent(input)),
            Ok(input.to_string())
        );
    }
}
