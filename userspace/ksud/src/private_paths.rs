//! Manage KoSU private paths (`/data/adb/{.ko,ko,pmods,pmods_update}` vs
//! standard `/data/adb/{ksud,ksu,modules,modules_update}`).

use anyhow::{Context, Result};
use std::fs;
use std::os::unix::fs::{symlink, FileTypeExt};
use std::path::Path;
use std::process::Command;

use crate::{defs, ksucalls, utils};

const STD_WORKING: &str = "/data/adb/ksu";
const PRIV_WORKING: &str = "/data/adb/ko";
const STD_BIN: &str = "bin";
const PRIV_BIN: &str = "t2v9q";
const STD_DAEMON: &str = "/data/adb/ksud";
const PRIV_DAEMON: &str = "/data/adb/.ko";
const STD_MODULES: &str = "/data/adb/modules";
const PRIV_MODULES: &str = "/data/adb/pmods";
const STD_MODULES_UPDATE: &str = "/data/adb/modules_update";
const PRIV_MODULES_UPDATE: &str = "/data/adb/pmods_update";

fn copy_contents(src: &Path, dst: &Path) -> Result<()> {
    if !src.is_dir() {
        return Ok(());
    }
    utils::ensure_dir_exists(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let src_item = entry.path();
        let ft = entry.file_type()?;
        if ft.is_socket() || ft.is_fifo() || ft.is_block_device() || ft.is_char_device() {
            continue;
        }
        let name = entry.file_name();
        let dst_item = dst.join(&name);
        if dst_item.exists() {
            if src_item.is_dir() && dst_item.is_dir() {
                copy_contents(&src_item, &dst_item)?;
                continue;
            }
            if dst_item.is_dir() {
                let _ = fs::remove_dir_all(&dst_item);
            } else {
                let _ = fs::remove_file(&dst_item);
            }
        }
        let status = Command::new("cp")
            .args(["-af"])
            .arg(&src_item)
            .arg(&dst_item)
            .status()
            .with_context(|| format!("failed to copy {} to {}", src_item.display(), dst_item.display()))?;
        if !status.success() {
            anyhow::bail!("cp -af {} {} exited with {status}", src_item.display(), dst_item.display());
        }
    }
    Ok(())
}

fn ensure_daemon_at(dst: &Path) -> Result<()> {
    if dst.exists() {
        return Ok(());
    }
    if let Ok(exe) = std::env::current_exe() {
        copy_file_if_exists(&exe, dst)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(dst, fs::Permissions::from_mode(0o755));
        }
    }
    Ok(())
}

fn copy_file_if_exists(src: &Path, dst: &Path) -> Result<()> {
    if !src.exists() {
        return Ok(());
    }
    if let Some(parent) = dst.parent() {
        utils::ensure_dir_exists(parent)?;
    }
    let _ = fs::remove_file(dst);
    let status = Command::new("cp")
        .args(["-af"])
        .arg(src)
        .arg(dst)
        .status()
        .with_context(|| format!("failed to copy {} to {}", src.display(), dst.display()))?;
    if !status.success() {
        anyhow::bail!("cp -af {} {} exited with {status}", src.display(), dst.display());
    }
    Ok(())
}

fn update_metamodule_symlink(old_mod_root: &str, new_mod_root: &str) {
    let link = Path::new("/data/adb/metamodule");
    let Ok(target) = fs::read_link(link) else {
        return;
    };
    let target_str = target.to_string_lossy();
    let old_prefix = format!("{old_mod_root}/");
    if let Some(rest) = target_str.strip_prefix(&old_prefix) {
        let new_target = format!("{new_mod_root}/{rest}");
        let _ = fs::remove_file(link);
        let _ = symlink(&new_target, link);
    }
}

fn refresh_bin_links(bin_dir: &Path, daemon_path: &str, old_link_name: &str, new_link_name: &str) {
    let _ = fs::remove_file(bin_dir.join(old_link_name));
    let link = bin_dir.join(new_link_name);
    let _ = fs::remove_file(&link);
    let _ = symlink(daemon_path, &link);

    let resetprop = bin_dir.join("resetprop");
    if resetprop.symlink_metadata().is_ok() {
        let _ = fs::remove_file(&resetprop);
        let _ = symlink(daemon_path, &resetprop);
    }
}

pub fn print_status() -> Result<()> {
    println!("{}", if defs::is_private_paths_enabled() { "enabled" } else { "disabled" });
    Ok(())
}

pub fn sync_kernel_feature() {
    let val = u64::from(defs::is_private_paths_enabled());
    let _ = ksucalls::set_feature(defs::PRIVATE_PATHS_FEATURE_ID, val);
}

pub fn set_enabled(enable: bool) -> Result<()> {
    let current = defs::is_private_paths_enabled();
    if current == enable {
        sync_kernel_feature();
        return print_status();
    }

    // Stop staged KoZygisk processes before moving/deleting their working directory
    // so binaries are not unlinked while running as "(deleted)".
    let restart_kozygisk = crate::kozygisk::is_operational()
        && (crate::kozygisk::is_monitor_running() || crate::kozygisk::is_daemon_running());
    crate::kozygisk::stop_for_migration();

    if enable {
        // Migrate standard -> private while kernel redirect is still OFF.
        copy_contents(Path::new(STD_WORKING), Path::new(PRIV_WORKING))?;
        let old_bin = Path::new(PRIV_WORKING).join(STD_BIN);
        let new_bin = Path::new(PRIV_WORKING).join(PRIV_BIN);
        if old_bin.is_dir() {
            copy_contents(&old_bin, &new_bin)?;
            let _ = fs::remove_dir_all(&old_bin);
        }
        copy_contents(Path::new(STD_MODULES), Path::new(PRIV_MODULES))?;
        copy_contents(Path::new(STD_MODULES_UPDATE), Path::new(PRIV_MODULES_UPDATE))?;
        copy_file_if_exists(Path::new(STD_DAEMON), Path::new(PRIV_DAEMON))?;
        ensure_daemon_at(Path::new(PRIV_DAEMON))?;
        if new_bin.is_dir() {
            refresh_bin_links(&new_bin, PRIV_DAEMON, "ksud", "kod");
        }
        update_metamodule_symlink(STD_MODULES, PRIV_MODULES);

        // Delete legacy paths BEFORE enabling kernel redirect so fs/namei.c
        // does not redirect STD_* removals onto the newly copied PRIV_* dirs.
        let _ = fs::remove_dir_all(STD_WORKING);
        let _ = fs::remove_dir_all(STD_MODULES);
        let _ = fs::remove_dir_all(STD_MODULES_UPDATE);
        let _ = fs::remove_file(STD_DAEMON);

        fs::write(defs::PRIVATE_PATHS_FLAG, b"1\n")
            .with_context(|| format!("failed to create {}", defs::PRIVATE_PATHS_FLAG))?;
        defs::set_private_paths_cache(true);
        sync_kernel_feature();
    } else {
        // Turn kernel redirect OFF first so copies hit real paths cleanly.
        let _ = ksucalls::set_feature(defs::PRIVATE_PATHS_FEATURE_ID, 0);

        let copy_res: Result<()> = (|| {
            copy_contents(Path::new(PRIV_WORKING), Path::new(STD_WORKING))?;
            let old_bin = Path::new(STD_WORKING).join(PRIV_BIN);
            let new_bin = Path::new(STD_WORKING).join(STD_BIN);
            if old_bin.is_dir() {
                copy_contents(&old_bin, &new_bin)?;
                let _ = fs::remove_dir_all(&old_bin);
            }
            copy_contents(Path::new(PRIV_MODULES), Path::new(STD_MODULES))?;
            copy_contents(Path::new(PRIV_MODULES_UPDATE), Path::new(STD_MODULES_UPDATE))?;
            copy_file_if_exists(Path::new(PRIV_DAEMON), Path::new(STD_DAEMON))?;
            ensure_daemon_at(Path::new(STD_DAEMON))?;
            Ok(())
        })();
        if let Err(e) = copy_res {
            sync_kernel_feature();
            return Err(e);
        }
        let new_bin = Path::new(STD_WORKING).join(STD_BIN);
        if new_bin.is_dir() {
            refresh_bin_links(&new_bin, STD_DAEMON, "kod", "ksud");
        }
        update_metamodule_symlink(PRIV_MODULES, STD_MODULES);

        let _ = fs::remove_file(defs::PRIVATE_PATHS_FLAG);
        defs::set_private_paths_cache(false);

        let _ = fs::remove_dir_all(PRIV_WORKING);
        let _ = fs::remove_dir_all(PRIV_MODULES);
        let _ = fs::remove_dir_all(PRIV_MODULES_UPDATE);
        let _ = fs::remove_file(PRIV_DAEMON);
        sync_kernel_feature();
    }

    let _ = crate::restorecon::lsetfilecon(defs::daemon_path(), crate::restorecon::KSU_CON);
    if !crate::kozygisk::guard_blocked() {
        let _ = fs::remove_file(Path::new(STD_WORKING).join(".dzg_quarantine"));
        let _ = fs::remove_file(Path::new(PRIV_WORKING).join(".dzg_quarantine"));
        let _ = fs::remove_file(Path::new(defs::KOZYGISK_WORK_DIR).join("quarantine"));
    }
    if restart_kozygisk {
        if let Err(e) = crate::kozygisk::ensure_armed() {
            log::warn!("failed to restart KoZygisk after private-paths switch: {e:#}");
        }
    }
    print_status()
}
