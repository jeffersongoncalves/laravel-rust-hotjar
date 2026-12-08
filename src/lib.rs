//! Hotjar tracking script for Laravel for Rust, configured from the database.
//!
//! [`HotjarSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `hotjar` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `hotjar` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotjarSettings {
    /// Hotjar site ID. Empty = no script.
    pub site_id: Option<String>,
    /// Snippet version (`hjsv`).
    pub version: i64,
}

impl Default for HotjarSettings {
    fn default() -> Self {
        Self {
            site_id: None,
            version: 6,
        }
    }
}

impl Settings for HotjarSettings {
    const GROUP: &'static str = "hotjar";
}

/// The Hotjar snippet, or `""` without a site ID.
#[must_use]
pub fn script(settings: &HotjarSettings, nonce: Option<&str>) -> String {
    let Some(site) = settings.site_id.as_deref().filter(|id| !id.is_empty()) else {
        return String::new();
    };
    format!(
        r"<script{}>
    (function(h,o,t,j,a,r){{
        h.hj=h.hj||function(){{(h.hj.q=h.hj.q||[]).push(arguments)}};
        h._hjSettings={{hjid:{},hjsv:{}}};
        a=o.getElementsByTagName('head')[0];
        r=o.createElement('script');r.async=1;
        r.src=t+h._hjSettings.hjid+j+h._hjSettings.hjsv;
        a.appendChild(r);
    }})(window,document,'https://static.hotjar.com/c/hotjar-','.js?sv=');
</script>",
        nonce_attribute(nonce),
        e(site),
        settings.version
    )
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<HotjarSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
