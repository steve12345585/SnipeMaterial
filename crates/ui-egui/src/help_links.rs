//! Where the Help menu's links go: the Snipe website, the Craft wiki and this app's repository

/// Help menu ids and the pages they open
pub(crate) const HELP_LINKS: &[(&str, &str)] = &[
    ("ui.help.tutorials", "https://craft.wiki/apps/snipematerial/getting-started/"),
    ("ui.help.releaseNotes", "https://github.com/steve12345585/SnipeMaterial/releases"),
    ("ui.help.requirements", "https://craft.wiki/apps/snipematerial/install-update/"),
    ("ui.help.docs", "https://craft.wiki/apps/snipematerial/overview/"),
    ("ui.help.automation", "https://github.com/steve12345585/SnipeMaterial/blob/main/docs/control-protocol.md"),
    ("ui.help.troubleshooting", "https://craft.wiki/apps/snipematerial/troubleshooting/"),
    ("ui.help.discord", "https://discord.gg/vs3eh5YhX"),
    ("ui.help.forum", "https://snipesearch.proboards.com/board/18/snipematerial"),
    ("ui.help.bug", "https://github.com/steve12345585/SnipeMaterial/issues/new"),
    ("ui.help.feedback", "https://snipebrowser.com/support"),
    ("ui.help.apps", "https://snipebrowser.com"),
    ("ui.help.website", "https://snipebrowser.com"),
    ("ui.help.news", "https://github.com/steve12345585/SnipeMaterial/releases"),
];

/// The page a Help menu id opens
pub(crate) fn url(id: &str) -> Option<&'static str> {
    HELP_LINKS.iter().find(|(link, _)| *link == id).map(|(_, url)| *url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_link_is_an_https_page_of_artcraft_or_this_repository() {
        for (id, url) in HELP_LINKS {
            let host = url.strip_prefix("https://").and_then(|rest| rest.split('/').next()).unwrap_or_default();
            assert!(["snipebrowser.com", "craft.wiki", "github.com", "discord.gg", "snipesearch.proboards.com"].contains(&host), "{id}: {url}");
            assert!(!url.contains("github.com") || url.contains("/steve12345585/SnipeMaterial"), "{id}: {url}");
        }
        assert_eq!(url("ui.help.docs"), Some("https://craft.wiki/apps/snipematerial/overview/"));
        assert_eq!(url("ui.about"), None);
    }
}
