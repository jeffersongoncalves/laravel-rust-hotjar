![Laravel Rust Hotjar](banners/laravel-rust-hotjar.png)

# Laravel Rust Hotjar

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-hotjar?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-hotjar/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-hotjar/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-hotjar/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-hotjar?style=flat-square)](LICENSE.md)

[Hotjar tracking script](https://www.hotjar.com) for [Laravel for Rust](https://laravel.com/rust), with its settings stored in the database: change them without a deploy.

Rust port of [jeffersongoncalves/laravel-hotjar](https://github.com/jeffersongoncalves/laravel-hotjar). The settings live in the same `settings` rows (group `hotjar`), through [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings), so a PHP app and a Rust app can share them.

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-hotjar = "0.1"
jeffersongoncalves-laravel-rust-settings = "0.1"
```

Register the settings provider (it creates the `settings` table):

```rust
providers.add(laravel_rust_settings::SettingsServiceProvider);
```

## Usage

```rust
use laravel_rust_hotjar::HotjarSettings;

laravel_rust_settings::save(&HotjarSettings {
    site_id: Some("1234567".into()),
    ..HotjarSettings::default()
})
.await?;

// in your layout's <head>; "" without a site ID
let hotjar = laravel_rust_hotjar::render().await?;
```

`render` adds the request's CSP nonce (`laravel::view::csp_nonce()`, set by [laravel-rust-security-headers](https://github.com/jeffersongoncalves/laravel-rust-security-headers)). `script(&settings, nonce)` renders from given settings.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `site_id` | `None` | Hotjar site ID. Empty renders nothing. |
| `version` | `6` | Snippet version (`hjsv`). |

Missing rows read as the defaults above (the PHP settings migration's values).

## Errors

`render` fails when the settings can't be read.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
