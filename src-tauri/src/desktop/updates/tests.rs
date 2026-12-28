use super::*;
use serde_json::json;

#[test]
fn the_embedded_plugin_configuration_must_require_signed_versions() {
    assert!(!configured(None));
    let mut config = json!({
        "pubkey": "fixture",
        "endpoints": [format!("{RELEASES}latest/download/latest.json")]
    });
    assert!(!configured(Some(&config)));
    config["requireSignedVersion"] = json!(true);
    assert!(configured(Some(&config)));
    for (field, invalid) in [
        ("endpoints", json!(["https://example.com/latest.json"])),
        ("pubkey", json!("  ")),
        ("dangerousAcceptInvalidCerts", json!(true)),
        ("dangerousAcceptInvalidHostnames", json!(true)),
        ("dangerousInsecureTransportProtocol", json!(true)),
        ("allowDowngrades", json!(true)),
    ] {
        let mut bad = config.clone();
        bad[field] = invalid;
        assert!(!configured(Some(&bad)), "{field}");
    }
}

#[test]
fn only_a_newer_stable_version_is_a_candidate() {
    let current = Version::new(0, 9, 0);
    for version in [
        "",
        "v1.0.0",
        "0.9.0",
        "0.8.9",
        "2.0.0-rc.3",
        "0.9.0+build",
        "1.2",
    ] {
        assert!(!newer(&current, version), "{version}");
    }
    assert!(newer(&current, "0.10.0"));
    assert!(newer(&current, "1.0.0"));
}

#[test]
fn each_installer_belongs_to_the_official_tag_for_the_current_package() {
    for (bundle, asset) in [
        (BundleType::AppImage, "Nexus.Stats_0.6.0_amd64.AppImage"),
        (BundleType::Rpm, "Nexus.Stats-0.6.0-1.x86_64.rpm"),
        (BundleType::Deb, "Nexus.Stats_0.6.0_amd64.deb"),
        (BundleType::App, "Nexus.Stats.app.tar.gz"),
        (BundleType::Nsis, "Nexus.Stats_0.6.0_x64-setup.exe"),
    ] {
        let url = Url::parse(&format!("{RELEASES}download/v0.6.0/{asset}")).unwrap();
        assert!(official_asset(&url, "0.6.0", Some(&bundle)));
        assert!(!official_asset(&url, "0.6.1", Some(&bundle)));
    }
}

#[test]
fn no_fork_cross_package_or_ambiguous_path_can_be_installed() {
    let url = format!("{RELEASES}download/v1.0.0/setup.exe");
    for invalid in [
        url.replace("https:", "http:"),
        url.replace("github.com", "github.com.example.com"),
        url.replace("github.com", "user@github.com"),
        url.replace("LINDECKER-Charles", "other"),
        url.replace("setup.exe", "path/setup.exe"),
        url.replace("setup.exe", "path%2Fsetup.exe"),
        url.replace("setup.exe", "package.deb"),
        format!("{url}?foo"),
        format!("{url}#note"),
    ] {
        let parsed = Url::parse(&invalid).unwrap();
        assert!(
            !official_asset(&parsed, "1.0.0", Some(&BundleType::Nsis)),
            "{invalid}"
        );
    }
}

#[test]
fn github_release_redirects_stay_on_https_github_hosts() {
    for url in [
        format!("{RELEASES}download/v1.0.0/latest.json"),
        "https://release-assets.githubusercontent.com/asset?temporary=1".to_owned(),
        "https://objects.githubusercontent.com/asset".to_owned(),
    ] {
        assert!(allowed_redirect(&Url::parse(&url).unwrap()));
    }
    for url in [
        "https://release-assets.githubusercontent.com.example.org/asset",
        "https://objects.githubusercontent.com:8080/asset",
        "https://github.com/other/project/releases/asset",
        "http://objects.githubusercontent.com/asset",
    ] {
        assert!(!allowed_redirect(&Url::parse(url).unwrap()));
    }
}

#[test]
fn a_second_request_cannot_enter_during_an_installation() {
    let state = Updates::default();
    let guard = state.0.try_lock().unwrap();
    assert!(state.0.try_lock().is_err());
    drop(guard);
    assert!(state.0.try_lock().is_ok());
}

#[test]
fn the_production_configuration_enables_the_updater() {
    let source = include_str!("../../../tauri.conf.json");
    let config: serde_json::Value = serde_json::from_str(source).unwrap();
    assert!(configured(config.pointer("/plugins/updater")));
}
