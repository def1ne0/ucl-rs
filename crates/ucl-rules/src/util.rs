pub fn line_of(src: &str, offset: usize) -> usize {
    let end = offset.min(src.len());
    1 + src.as_bytes()[..end].iter()
        .filter(|&&b| b == b'\n')
        .count()
}

pub(crate) fn is_secret_key_name(name: &str) -> bool {
    const PARTS: &[&str] = &[
        "password",
        "passwd",
        "pwd",
        "secret",
        "token",
        "api_key",
        "apikey",
        "private_key",
        "access_key",
        "client_secret",
        "credentials",
        "passphrase",
    ];

    let lower = name.to_ascii_lowercase();
    PARTS.iter().any(|p| lower.contains(p))
}

pub(crate) fn is_secret_shaped(value: &str) -> bool {
    let is_alnum = |s: &str| {
        !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric())
    };

    // AWS access key id: AKIA + 16 uppercase letters/digits
    if
        value.len() == 20 &&
        value.starts_with("AKIA") &&
        value[4..].bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return true;
    }

    // GitHub tokens: gh[pousr]_ + >= 30 alphanumerics
    if let Some(rest) = value.strip_prefix("gh") {
        if let Some(underscore) = rest.find('_') {
            let (kind, tail) = rest.split_at(underscore);

            if kind.len() == 1 && "pousr".contains(kind) {
                if let Some(tok) = tail.strip_prefix('_') {
                    if tok.len() >= 30 && is_alnum(tok) {
                        return true;
                    }
                }
            }
        }
    }

    // OpenAI-style: sk- + >= 20 alphanumerics
    if let Some(rest) = value.strip_prefix("sk-") {
        if rest.len() >= 20 && is_alnum(rest) {
            return true;
        }
    }

    // Slack tokens: xox[baprs]-...
    if value.starts_with("xox") && value.len() > 10 && value.contains('-') {
        return true;
    }

    // Google API key: AIza + 35 url-safe chars
    if value.len() == 39 && value.starts_with("AIza") {
        return true;
    }

    // JWT: two/three dot-separated base64 segments starting with `eyJ`
    if value.starts_with("eyJ") && value.matches('.').count() >= 2 {
        return true;
    }

    // PEM private key block
    if value.starts_with("-----BEGIN") && value.contains("PRIVATE KEY") {
        return true;
    }
    false
}

