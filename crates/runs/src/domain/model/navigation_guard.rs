use crate::domain::model::preview_url::PreviewUrl;

/// What a preview may show: loopback pages only, never the app's own (its dev server's port: a
/// page served there inside the app's window would be treated as the app itself).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NavigationGuard {
    refused_ports: Vec<u16>,
}

impl NavigationGuard {
    /// Refuses the loopback origins on `refused_ports` (the app's dev server).
    pub fn refusing_ports(refused_ports: Vec<u16>) -> Self {
        Self { refused_ports }
    }

    /// Whether `url` may be shown.
    pub fn allows(&self, url: &PreviewUrl) -> bool {
        !self.refused_ports.contains(&url.port())
    }

    /// Whether the page may go to `url` by itself (a link, a redirect): a loopback page it
    /// allows, or a blank page.
    pub fn allows_text(&self, url: &str) -> bool {
        url == "about:blank" || PreviewUrl::parse(url, self).is_ok()
    }

    pub fn refused_ports(&self) -> &[u16] {
        &self.refused_ports
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_s_own_origin_is_refused_on_every_loopback_name() {
        let guard = NavigationGuard::refusing_ports(vec![1420]);
        assert!(!guard.allows_text("http://localhost:1420/"));
        assert!(!guard.allows_text("http://127.0.0.1:1420/src/App.tsx"));
        assert!(guard.allows_text("http://localhost:5173/"));
        assert!(guard.allows_text("about:blank"));
        assert!(!guard.allows_text("https://example.com/"));
    }
}
