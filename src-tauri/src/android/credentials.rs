//! Private Rust-to-Kotlin plugin. No capability exposes these commands to the webview.
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use nexus_stats_core::error::{CoreError, CoreResult};
use nexus_stats_core::secrets::{Secret, SecretStore};
use serde_json::json;
use tauri::plugin::{Builder, PluginHandle, TauriPlugin};
use tauri::{AppHandle, Manager, Wry};

#[derive(Clone)]
pub struct SystemStore(PluginHandle<Wry>);

pub fn plugin() -> TauriPlugin<Wry> {
    Builder::new("credentials")
        .setup(|app, api| {
            let handle =
                api.register_android_plugin("io.nexusstats.credentials", "CredentialStore")?;
            app.manage(SystemStore(handle));
            Ok(())
        })
        .build()
}

impl SystemStore {
    pub fn for_app(app: &AppHandle) -> Self {
        app.state::<Self>().inner().clone()
    }
}

fn unavailable() -> CoreError {
    CoreError::System("credential store unavailable".into())
}

impl SecretStore for SystemStore {
    fn read(&self, name: &str) -> CoreResult<Option<Secret>> {
        let data = self
            .0
            .run_mobile_plugin::<Option<String>>("read", json!({ "name": name }))
            .map_err(|_| unavailable())?;
        data.map(|encoded| {
            let bytes = STANDARD.decode(encoded).map_err(|_| unavailable())?;
            String::from_utf8(bytes)
                .map(Secret::new)
                .map_err(|_| unavailable())
        })
        .transpose()
    }

    fn write(&self, name: &str, secret: &Secret) -> CoreResult<()> {
        // Keep arbitrary UTF-8 out of JNI's modified UTF-8 string conversion.
        let data = STANDARD.encode(secret.expose());
        self.0
            .run_mobile_plugin("write", json!({ "name": name, "data": data }))
            .map_err(|_| unavailable())
    }

    fn delete(&self, name: &str) -> CoreResult<()> {
        self.0
            .run_mobile_plugin("delete", json!({ "name": name }))
            .map_err(|_| unavailable())
    }
}
