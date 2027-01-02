//! Settings that come from the environment, which compose.yaml sets.

use std::collections::HashSet;
use std::path::PathBuf;

/// The old home address, which only sends visitors to the public one if there is one.
pub const MOVED_HOST: &str = "printshop.local";

#[derive(Clone, Debug)]
pub struct Config {
    /// Pages and icons that come with printshop.
    pub static_files: PathBuf,
    /// What `npm run build` in web/ writes.
    pub built_page: PathBuf,
    pub data: PathBuf,
    pub port: u16,
    /// The folder with projects, if the owner has one.
    pub prints: Option<PathBuf>,
    /// The address that needs a passkey. Without one, printshop only answers on the home network.
    pub public_host: Option<String>,
    /// The names it answers to. Another website can't get at it through the owner's browser under its own.
    pub hosts: HashSet<String>,
    /// Whether only this computer and the home network are answered. For when no Caddy in front sees to that.
    pub home_only: bool,
    /// Whether https://printshop.local works on devices that trust the certificate from https.sh.
    pub local_https: bool,
    /// Where the sign-in page sends strangers who wanted the demo. Without one, it doesn't mention a demo.
    pub demo_url: String,
    pub bambu_api: String,
    pub printer_port: u16,
    /// Where releases of printshop are listed.
    pub releases_api: String,
    /// The folder it's installed in, for the commands that the page shows.
    pub install_dir: String,
    /// Whether this is the Mac app's server, which has no terminal commands to offer.
    pub mac_app: bool,
    /// Whether update.sh, or the Mac app, installs what's asked for in `updates`.
    pub updates_on: bool,
    pub updates: PathBuf,
}

impl Config {
    pub fn from_environment() -> Result<Self, String> {
        Self::read(|name| std::env::var(name).ok())
    }

    pub fn read(get: impl Fn(&str) -> Option<String>) -> Result<Self, String> {
        let or = |name: &str, usual: &str| get(name).unwrap_or_else(|| usual.to_owned());
        let is_on = |name: &str| get(name).as_deref() == Some("1");
        let port = |name: &str, usual: &str| {
            or(name, usual).trim().parse().map_err(|_| format!("{name} needs to be a number up to 65535"))
        };
        let app = PathBuf::from(or("APP_DIR", "/app"));
        let public_host = Some(or("PUBLIC_HOST", "").to_lowercase()).filter(|host| !host.is_empty());
        let hosts = or("HOSTS", "printshop.local,printshop.orb.local,localhost,127.0.0.1");
        Ok(Self {
            static_files: app.join("static"),
            built_page: app.join("dist"),
            data: or("DATA_DIR", "/data").into(),
            port: port("PORT", "8080")?,
            prints: get("PRINTS_DIR").filter(|_| is_on("PRINTS_ON")).map(PathBuf::from),
            hosts: hosts.split(',').map(str::to_owned).chain(public_host.clone()).collect(),
            home_only: is_on("HOME_ONLY"),
            local_https: is_on("LOCAL_HTTPS") && public_host.is_none(),
            public_host,
            demo_url: or("DEMO_URL", ""),
            bambu_api: or("BAMBU_API", "https://api.bambulab.com"),
            printer_port: port("BAMBU_MQTT_PORT", "8883")?,
            releases_api: or("RELEASES_API", "https://api.github.com"),
            install_dir: or("INSTALL_DIR", ""),
            mac_app: is_on("MAC_APP"),
            updates_on: is_on("UPDATES"),
            updates: or("UPDATES_DIR", "/updates").into(),
        })
    }

    /// The certificate that a device at home trusts once.
    pub fn local_certificate(&self) -> PathBuf {
        self.data.join("printshop-local.crt")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(settings: &[(&str, &str)]) -> Config {
        Config::read(|name| settings.iter().find(|(key, _)| *key == name).map(|(_, value)| (*value).to_owned()))
            .unwrap()
    }

    #[test]
    fn whats_missing() {
        let config = with(&[]);
        assert_eq!((config.port, config.printer_port, config.data), (8080, 8883, "/data".into()));
        assert!(config.public_host.is_none() && config.prints.is_none() && !config.local_https && !config.updates_on);
        assert!(config.hosts.contains("printshop.local") && config.hosts.contains("localhost"));
    }

    #[test]
    fn a_public_address_is_known_and_replaces_https_at_home() {
        let config = with(&[("PUBLIC_HOST", "Shop.Example.test"), ("LOCAL_HTTPS", "1"), ("PRINTS_DIR", "/prints")]);
        assert_eq!(config.public_host.as_deref(), Some("shop.example.test"));
        assert!(config.hosts.contains("shop.example.test") && !config.local_https);
        assert!(config.prints.is_none(), "only with PRINTS_ON");
        assert!(
            with(&[("PUBLIC_HOST", ""), ("LOCAL_HTTPS", "1")]).local_https,
            "as compose.yaml passes it when it's unset"
        );
    }

    #[test]
    fn a_port_has_to_be_one() {
        assert!(Config::read(|name| (name == "PORT").then(|| "http".to_owned())).is_err());
    }
}
