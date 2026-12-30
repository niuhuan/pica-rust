//! 设备身份：`nonce` 和 `app-uuid`。

use crate::errors::{Error, Result};

const NONCE_ALPHABET: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
const HEX: &[u8] = b"0123456789abcdef";

/// 生成一个 `nonce`：32 个随机的小写字母或数字，和官方客户端的格式一致。
///
/// 应用应在首次启动时生成一次并保存，之后一直复用。
pub fn generate_nonce() -> Result<String> {
    random_string(NONCE_ALPHABET)
}

/// 生成一个 `app-uuid`：32 个随机的小写十六进制字符，和官方客户端去掉横线的 UUID 格式一致。
///
/// 应用应在首次启动时生成一次并保存，之后一直复用。
pub fn generate_app_uuid() -> Result<String> {
    random_string(HEX)
}

fn random_string(alphabet: &[u8]) -> Result<String> {
    // 用拒绝采样避免取模带来的偏差。
    let limit = (256 / alphabet.len() * alphabet.len()) as u16;
    let mut out = String::with_capacity(32);
    let mut buf = [0u8; 64];
    while out.len() < 32 {
        getrandom::fill(&mut buf)
            .map_err(|err| Error::InvalidArgument(format!("random: {err}")))?;
        for byte in buf {
            if (byte as u16) < limit && out.len() < 32 {
                out.push(alphabet[byte as usize % alphabet.len()] as char);
            }
        }
    }
    Ok(out)
}

pub(crate) fn check_header_value(name: &str, value: &str) -> Result<()> {
    if value.is_empty() {
        return Err(Error::InvalidArgument(format!("{name} is empty")));
    }
    if !value.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
        return Err(Error::InvalidArgument(format!(
            "{name} must be visible ASCII without spaces"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_values_have_official_shapes() {
        let nonce = generate_nonce().unwrap();
        assert_eq!(nonce.len(), 32);
        assert!(nonce.bytes().all(|b| NONCE_ALPHABET.contains(&b)));
        let uuid = generate_app_uuid().unwrap();
        assert_eq!(uuid.len(), 32);
        assert!(uuid.bytes().all(|b| HEX.contains(&b)));
        assert_ne!(generate_nonce().unwrap(), nonce);
    }

    #[test]
    fn header_values_are_checked() {
        assert!(check_header_value("nonce", "").is_err());
        assert!(check_header_value("nonce", "has space").is_err());
        assert!(check_header_value("nonce", "换行").is_err());
        assert!(check_header_value("nonce", "abc123").is_ok());
    }
}
