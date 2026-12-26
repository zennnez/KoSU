use anyhow::Result;
use rust_embed::RustEmbed;

#[cfg(target_os = "android")]
mod android {
    use crate::assets::Asset;
    use crate::defs::{binary_dir, daemon_path, is_private_paths_enabled};
    use crate::utils::ensure_binary;

    pub fn resetprop_path() -> &'static str {
        if is_private_paths_enabled() {
            "/data/adb/ko/t2v9q/resetprop"
        } else {
            "/data/adb/ksu/bin/resetprop"
        }
    }

    pub fn busybox_path() -> &'static str {
        if is_private_paths_enabled() {
            "/data/adb/ko/t2v9q/busybox"
        } else {
            "/data/adb/ksu/bin/busybox"
        }
    }

    pub fn bootctl_path() -> &'static str {
        if is_private_paths_enabled() {
            "/data/adb/ko/t2v9q/bootctl"
        } else {
            "/data/adb/ksu/bin/bootctl"
        }
    }

    pub fn ensure_binaries(ignore_if_exist: bool) -> anyhow::Result<()> {
        for file in Asset::iter() {
            if file == "ksuinit"
                || file == "waitsys"
                || file.ends_with(".ko")
                || file.starts_with("kozygisk")
                || file.starts_with("libkozygisk")
                || file == "libsys_bridge.so"
            {
                // don't extract internal executables, kernel modules, and built-in zygisk assets
                continue;
            }
            let path = std::path::PathBuf::from(format!("{}{}", binary_dir(), file));
            // Match ensure_binary's exists semantics before fetching/decompressing the asset.
            if ignore_if_exist && path.exists() {
                continue;
            }
            let asset =
                Asset::get(&file).ok_or_else(|| anyhow::anyhow!("asset not found: {file}"))?;
            ensure_binary(path, &asset.data, ignore_if_exist)?;
        }

        // Create resetprop -> ksud symlink (resetprop is now built into ksud)
        let resetprop_link = resetprop_path();
        let _ = std::fs::remove_file(resetprop_link);
        std::os::unix::fs::symlink(daemon_path(), resetprop_link)?;

        Ok(())
    }
}

#[cfg(target_os = "android")]
pub use android::*;

#[cfg(all(target_arch = "aarch64", target_os = "android"))]
#[derive(RustEmbed)]
#[folder = "bin/aarch64"]
struct Asset;

#[cfg(all(target_arch = "arm", target_os = "android"))]
#[derive(RustEmbed)]
#[folder = "bin/arm"]
struct Asset;

#[cfg(all(target_arch = "x86_64", target_os = "android"))]
#[derive(RustEmbed)]
#[folder = "bin/x86_64"]
struct Asset;

#[cfg(all(target_arch = "riscv64", target_os = "android"))]
#[derive(RustEmbed)]
#[folder = "bin/riscv64"]
struct Asset;

// If not Android, ie. macos, linux, windows, include both
#[cfg(not(target_os = "android"))]
#[derive(RustEmbed)]
#[folder = "bin"]
struct Asset;

#[allow(unused)]
pub fn get_asset_data(name: &str) -> Result<std::borrow::Cow<'static, [u8]>> {
    let asset = Asset::get(name).ok_or_else(|| anyhow::anyhow!("asset not found: {name}"))?;
    Ok(asset.data)
}

pub fn get_asset(name: &str) -> Result<Box<dyn AsRef<[u8]>>> {
    let asset = Asset::get(name).ok_or_else(|| anyhow::anyhow!("asset not found: {name}"))?;
    Ok(Box::new(asset.data))
}

pub fn list_supported_kmi() -> std::vec::Vec<std::string::String> {
    let mut list = Vec::new();
    for file in Asset::iter() {
        // kmi_name = "xxx_kernelsu.ko"
        if let Some(kmi) = file.strip_suffix("_kernelsu.ko") {
            list.push(kmi.to_string());
        }
    }
    list
}
