use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};


pub struct BruxAssets;

impl AssetSource for BruxAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes: Option<&'static [u8]> = match path {
            "icons/min.svg" => Some(include_bytes!("../assets/icons/min.svg")),
            "icons/max.svg" => Some(include_bytes!("../assets/icons/max.svg")),
            "icons/close.svg" => Some(include_bytes!("../assets/icons/close.svg")),
            "icons/restore.svg" => Some(include_bytes!("../assets/icons/restore.svg")),
            "icons/logo-left.svg" => Some(include_bytes!("../assets/icons/logo-left.svg")),
            "icons/logo-right.svg" => Some(include_bytes!("../assets/icons/logo-right.svg")),
            "icons/logo-bar.svg" => Some(include_bytes!("../assets/icons/logo-bar.svg")),
            "icons/hosts.svg" => Some(include_bytes!("../assets/icons/hosts.svg")),
            "icons/sftp.svg" => Some(include_bytes!("../assets/icons/sftp.svg")),
            "icons/vault.svg" => Some(include_bytes!("../assets/icons/vault.svg")),
            "icons/settings.svg" => Some(include_bytes!("../assets/icons/settings.svg")),
          _ => None,
       };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let all = [
            "icons/min.svg", 
            "icons/max.svg", 
            "icons/close.svg", 
            "icons/restore.svg", 
            "icons/logo-left.svg",
            "icons/logo-right.svg",
            "icons/logo-bar.svg",
            "icons/hosts.svg",
            "icons/sftp.svg",
            "icons/vault.svg",
            "icons/settings.svg",
        ];
        Ok(all
            .into_iter()
            .filter(|p| p.starts_with(path))
            .map(SharedString::from)
            .collect())
    }
}


