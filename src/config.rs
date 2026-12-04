#[cfg(not(feature = "lib"))]
use std::fs;
#[cfg(not(feature = "lib"))]
use std::path::Path;
use serde::Deserialize;
use std::fmt;

use base64::prelude::*;

#[cfg(not(feature = "lib"))]
const CONFIG_FILE: &str = "gracenet_client.toml";
#[cfg(not(feature = "lib"))]
const LEGACY_CONFIG_FILE: &str = "gracenet.toml";

fn default_enable_logging() -> bool {
    true
}

#[derive(Clone, Deserialize)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub enable_ssl: bool,
    /// Write GraceNet diagnostics to gracenet-client.log.
    /// Defaults to true so existing configuration files keep their current behavior.
    #[serde(default = "default_enable_logging")]
    pub enable_logging: bool,
    pub client_secret_key: String,
    pub server_public_key: String,
}

// Keep credentials out of accidental debug logs. The keys are still available to the
// networking code, but Debug output never includes their contents.
impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("host", &self.host)
            .field("port", &self.port)
            .field("enable_ssl", &self.enable_ssl)
            .field("enable_logging", &self.enable_logging)
            .field("client_secret_key", &"[REDACTED]")
            .field("server_public_key", &"[REDACTED]")
            .finish()
    }
}

impl Default for Config {
    fn default() -> Self {
        Config {
            host: "127.0.0.1".to_string(),
            #[cfg(feature="eldenring")]
            port: 10901,
            #[cfg(feature="armoredcore6")]
            port: 10902,
            enable_ssl: false,
            enable_logging: true,
            client_secret_key: "j+7K1pfsAE1W82FCRyJbs65BHInOQ+xN9qog0sjDpTM=".to_string(),
            server_public_key: "KUdoBOUIdx1mmn9oOpFggrGUgTb3ljoO3l+R4tyYpUo=".to_string(),
        }
    }
}

impl Config {
    pub fn client_secret_key(&self) -> Vec<u8> {
        BASE64_STANDARD.decode(self.client_secret_key.as_str()).unwrap()
    }

    pub fn server_public_key(&self) -> Vec<u8> {
        BASE64_STANDARD.decode(self.server_public_key.as_str()).unwrap()
    }
}

#[cfg(not(feature = "lib"))]
pub(crate) fn read_config_file(plugin_dir: &Path) -> Option<Config> {
    let config_path = plugin_dir.join(CONFIG_FILE);

    // Support the old filename during upgrades. The new filename always takes precedence.
    let contents = match fs::read_to_string(&config_path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            fs::read_to_string(plugin_dir.join(LEGACY_CONFIG_FILE)).ok()?
        }
        Err(_) => return None,
    };

    toml::from_str(contents.as_str()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG_WITHOUT_LOGGING: &str = r#"
host = "localhost"
port = 10901
enable_ssl = false
client_secret_key = "client-secret-test-value"
server_public_key = "server-public-test-value"
"#;

    #[test]
    fn logging_defaults_to_enabled_for_existing_config_files() {
        let config: Config = toml::from_str(CONFIG_WITHOUT_LOGGING).unwrap();
        assert!(config.enable_logging);
    }

    #[test]
    fn logging_can_be_disabled_in_toml() {
        let config: Config =
            toml::from_str(&format!("{CONFIG_WITHOUT_LOGGING}\nenable_logging = false")).unwrap();
        assert!(!config.enable_logging);
    }

    #[test]
    fn debug_output_redacts_both_keys() {
        let config: Config = toml::from_str(CONFIG_WITHOUT_LOGGING).unwrap();
        let output = format!("{config:?}");

        assert!(!output.contains(&config.client_secret_key));
        assert!(!output.contains(&config.server_public_key));
        assert!(output.contains("[REDACTED]"));
    }

    #[cfg(not(feature = "lib"))]
    #[test]
    fn renamed_config_is_preferred_and_legacy_name_is_supported() {
        use std::time::{SystemTime, UNIX_EPOCH};

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let plugin_dir = std::env::temp_dir().join(format!(
            "gracenet-config-test-{}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(&plugin_dir).unwrap();

        let legacy_path = plugin_dir.join(LEGACY_CONFIG_FILE);
        fs::write(&legacy_path, CONFIG_WITHOUT_LOGGING).unwrap();
        assert_eq!(
            read_config_file(&plugin_dir).unwrap().host,
            "localhost"
        );

        let new_config = CONFIG_WITHOUT_LOGGING.replace("localhost", "new-config");
        fs::write(plugin_dir.join(CONFIG_FILE), new_config).unwrap();
        assert_eq!(
            read_config_file(&plugin_dir).unwrap().host,
            "new-config"
        );

        fs::remove_dir_all(plugin_dir).unwrap();
    }
}
