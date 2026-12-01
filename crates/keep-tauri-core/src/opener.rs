use url::Url;

/// Safely opens external http / https / mailto links only.
pub fn open_external_url(raw_url: &str) -> Result<(), String> {
    let parsed = Url::parse(raw_url.trim()).map_err(|e| format!("链接地址无效: {e}"))?;
    match parsed.scheme() {
        "http" | "https" | "mailto" => {
            #[cfg(not(any(target_os = "android", target_os = "ios")))]
            {
                open::that(parsed.as_str()).map_err(|e| format!("无法打开外部链接: {e}"))?;
            }
            Ok(())
        }
        other => Err(format!("不支持的链接协议: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsafe_schemes() {
        assert!(open_external_url("file:///C:/Windows/win.ini").is_err());
        assert!(open_external_url("javascript:alert(1)").is_err());
    }
}
