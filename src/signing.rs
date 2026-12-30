//! 请求签名。

use data_encoding::HEXLOWER;

/// 计算签名：`hex(HMAC-SHA256(secret, lower(path_and_query + time + nonce + method + api_key)))`。
///
/// `path_and_query` 不含域名和开头的 `/`，有查询串时包含 `?` 及其后面的原文。
pub fn signature(
    secret: &str,
    path_and_query: &str,
    time: &str,
    nonce: &str,
    method: &str,
    api_key: &str,
) -> String {
    let raw = format!("{path_and_query}{time}{nonce}{method}{api_key}").to_lowercase();
    let mac = hmac_sha256::HMAC::mac(raw.as_bytes(), secret.as_bytes());
    HEXLOWER.encode(&mac)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmac_matches_rfc_4231_case_2() {
        let mac = hmac_sha256::HMAC::mac(b"what do ya want for nothing?", b"Jefe");
        assert_eq!(
            HEXLOWER.encode(&mac),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn signature_lowercases_the_whole_input() {
        let upper = signature("secret", "Comics?page=1", "1700000000", "abc", "GET", "KEY");
        let lower = signature("secret", "comics?page=1", "1700000000", "abc", "get", "key");
        assert_eq!(upper, lower);
        assert_eq!(upper.len(), 64);
    }
}
