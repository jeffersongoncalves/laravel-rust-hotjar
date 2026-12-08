use laravel_rust_hotjar::{HotjarSettings, script};

#[test]
fn renders_the_snippet_with_site_and_version() {
    let html = script(
        &HotjarSettings {
            site_id: Some("1234567".into()),
            ..HotjarSettings::default()
        },
        Some("n"),
    );
    assert!(html.starts_with(r#"<script nonce="n">"#));
    assert!(html.contains("h._hjSettings={hjid:1234567,hjsv:6};"));
}

#[test]
fn renders_nothing_without_a_site_id() {
    assert_eq!(script(&HotjarSettings::default(), None), "");
}
