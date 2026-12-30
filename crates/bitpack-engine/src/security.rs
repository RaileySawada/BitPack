use crate::{Error, Result};
use std::path::PathBuf;

/// Use the same portable policy on every platform, including Windows device names.
pub fn safe_relative(name: &str) -> Result<PathBuf> {
    let normalized = name.replace('\\', "/");
    if normalized.len() > 4096 || normalized.split('/').count() > 65 {
        return Err(Error::Invalid("Archive path exceeds safety limits".into()));
    }
    let mut result = PathBuf::new();
    for part in normalized.trim_end_matches('/').split('/') {
        let stem = part
            .split('.')
            .next()
            .unwrap_or("")
            .trim_end_matches(' ')
            .replace('¹', "1")
            .replace('²', "2")
            .replace('³', "3")
            .to_ascii_uppercase();
        let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && stem.as_bytes()[3].is_ascii_digit());
        if part.is_empty()
            || part == "."
            || part == ".."
            || part.ends_with(['.', ' '])
            || part
                .chars()
                .any(|c| c.is_control() || ":<>\"|?*".contains(c))
            || reserved
        {
            return Err(Error::Invalid(format!(
                "Unsafe or non-portable archive path: {name}"
            )));
        }
        result.push(part);
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_unsafe_names() {
        for name in [
            "../escape",
            "/absolute",
            "C:/file",
            "a/../../x",
            "a\\..\\x",
            "NUL.txt",
            "NUL .txt",
            "COM¹.txt",
            "a:stream",
            "trailing.",
            "a//b",
        ] {
            assert!(safe_relative(name).is_err(), "{name}");
        }
        assert_eq!(
            safe_relative("folder/file.txt").unwrap(),
            PathBuf::from("folder/file.txt")
        );
    }
}
