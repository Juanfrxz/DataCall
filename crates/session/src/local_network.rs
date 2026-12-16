//! Allow only Microsoft 365 destinations. Shared with the two HTTP connectors.
pub const DOMAINS: &[&str] = &[
    "teams.microsoft.com",
    "cloud.microsoft",
    "graph.microsoft.com",
    "login.microsoft.com",
    "login.microsoftonline.com",
    "microsoftonline.com",
    "microsoftonline-p.com",
    "microsoft365.com",
    "myaccount.microsoft.com",
    "account.microsoft.com",
    "whiteboard.microsoft.com",
    "office.com",
    "office.net",
    "office365.com",
    "skype.com",
    "sharepoint.com",
    "sharepointonline.com",
    "onedrive.com",
    "onedrive.live.com",
    "teams.live.com",
    "login.live.com",
    "account.live.com",
    "storage.live.com",
    "outlook.live.com",
    "mcas.ms",
    "msauth.net",
    "msauthimages.net",
    "msftauth.net",
    "msftauthimages.net",
    "msftidentity.com",
    "msidentity.com",
    "static.microsoft",
    "usercontent.microsoft",
    "live.net",
    "sfx.ms",
    "microsoftpersonalcontent.com",
    "auth.microsoft.com",
    "login.windows.net",
    "hip.live.com",
    "office.live.com",
    "shellprod.msocdn.com",
    "lync.com",
    "officeapps.live.com",
    "skypeassets.com",
];

pub fn allowed_host(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
        && DOMAINS.iter().any(|d| {
            host == *d
                || host
                    .strip_suffix(d)
                    .is_some_and(|prefix| prefix.ends_with('.'))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allowlist_uses_full_dns_labels() {
        for name in [
            "GRAPH.microsoft.com",
            "teams.cloud.microsoft",
            "login.microsoftonline.com",
            "emea.msg.teams.microsoft.com",
            "a.sharepoint.com",
            "res.cdn.office.net",
        ] {
            assert!(allowed_host(name), "{name}");
        }
        for name in [
            "api.github.com",
            "www.googleapis.com",
            "localhost",
            "127.0.0.1",
            "graph.microsoft.com.example",
            "notsharepoint.com",
            "x..office.net",
            "cdn.example.org",
            "user@graph.microsoft.com",
            "office.com:8080",
            "",
        ] {
            assert!(!allowed_host(name), "{name}");
        }
    }
}
