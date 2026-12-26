#[cfg(target_os = "android")]
mod android {
    use std::path::Path;
    use std::sync::atomic::{AtomicU8, Ordering};
    use std::time::Duration;

    pub const BOOT_STAGE_TIMEOUT: Duration = Duration::from_secs(35);
    pub const HOT_INSTALL_SCRIPT_TIMEOUT: Duration = Duration::from_secs(30);
    pub const EMULATED_SOFT_REBOOT_TIMEOUT: Duration = Duration::from_secs(5);
    pub const WAITSYS_READY_TIMEOUT: Duration = Duration::from_secs(2);
    pub const WAITSYS_STOP_TIMEOUT: Duration = Duration::from_secs(5);
    pub const BOOTLOG_TIMEOUT: &str = "30s";

    pub const ADB_DIR: &str = "/data/adb/";
    pub const PRIVATE_PATHS_FLAG: &str = "/data/adb/.ko_private_paths";
    pub const PRIVATE_PATHS_FEATURE_ID: u32 = 17;

    static PRIVATE_PATHS_OVERRIDE: AtomicU8 = AtomicU8::new(0);

    pub fn is_private_paths_enabled() -> bool {
        match PRIVATE_PATHS_OVERRIDE.load(Ordering::Relaxed) {
            1 => false,
            2 => true,
            _ => {
                let enabled = Path::new(PRIVATE_PATHS_FLAG).exists();
                PRIVATE_PATHS_OVERRIDE.store(if enabled { 2 } else { 1 }, Ordering::Relaxed);
                enabled
            }
        }
    }

    pub fn set_private_paths_cache(enabled: bool) {
        PRIVATE_PATHS_OVERRIDE.store(if enabled { 2 } else { 1 }, Ordering::Relaxed);
    }

    macro_rules! path_fn {
        ($(#[$meta:meta])* $name:ident, $std_path:expr, $priv_path:expr) => {
            $(#[$meta])*
            #[inline]
            pub fn $name() -> &'static str {
                if is_private_paths_enabled() {
                    $priv_path
                } else {
                    $std_path
                }
            }
        };
    }

    path_fn!(working_dir, "/data/adb/ksu/", "/data/adb/ko/");
    path_fn!(binary_dir, "/data/adb/ksu/bin/", "/data/adb/ko/t2v9q/");
    path_fn!(library_dir, "/data/adb/ksu/lib/", "/data/adb/ko/lib/");
    path_fn!(log_dir, "/data/adb/ksu/log/", "/data/adb/ko/log/");
    path_fn!(sulogd_lock_path, "/data/adb/ksu/sulogd.lock", "/data/adb/ko/sulogd.lock");

    path_fn!(profile_dir, "/data/adb/ksu/profile/", "/data/adb/ko/profile/");
    path_fn!(profile_selinux_dir, "/data/adb/ksu/profile/selinux/", "/data/adb/ko/profile/selinux/");
    path_fn!(profile_template_dir, "/data/adb/ksu/profile/templates/", "/data/adb/ko/profile/templates/");

    path_fn!(ksurc_path, "/data/adb/ksu/.ksurc", "/data/adb/ko/.ksurc");
    path_fn!(daemon_path, "/data/adb/ksud", "/data/adb/.ko");
    path_fn!(libadb_path, "/data/adb/ksu/lib/libknockoutadb.so", "/data/adb/ko/lib/libknockoutadb.so");
    path_fn!(daemon_link_path, "/data/adb/ksu/bin/ksud", "/data/adb/ko/t2v9q/kod");

    path_fn!(module_dir, "/data/adb/modules/", "/data/adb/pmods/");
    path_fn!(module_update_dir, "/data/adb/modules_update/", "/data/adb/pmods_update/");
    pub const METAMODULE_DIR: &str = "/data/adb/metamodule/";
    // Replaced module dirs are parked here until the next boot
    path_fn!(hot_install_trash_dir, "/data/adb/ksu/hot_install_trash/", "/data/adb/ko/hot_install_trash/");

    // Preferred first: /metadata/vold (root:root 0700) hides best and does not
    // bump /metadata's nlink; else /metadata/watchdog (like Magisk); else /metadata.
    pub const PREINIT_DIR_VOLD: &str = "/metadata/vold/ko/";
    pub const PREINIT_DIR_WATCHDOG: &str = "/metadata/watchdog/ko/";
    pub const PREINIT_DIR_DEFAULT: &str = "/metadata/ko/";
    pub const METADATA_FILE_CON: &str = "u:object_r:metadata_file:s0";
    pub const VOLD_METADATA_FILE_CON: &str = "u:object_r:vold_metadata_file:s0";
    pub const MODULES_RC_FILE: &str = "modules.rc";
    pub const MODULES_RC_TMP_FILE: &str = ".modules.rc.tmp";
    // Module preinit dirs are synced to PREINIT_DIR_*/preinit/<id>/ and run by the kernel's runner
    pub const PREINIT_SUBDIR: &str = "preinit";
    pub const PREINIT_MANIFEST_FILE: &str = ".manifest";
    pub const PREINIT_BOOTCOUNT_FILE: &str = ".preinit_bootcount";
    path_fn!(preinit_status_path, "/data/adb/ksu/preinit_status", "/data/adb/ko/preinit_status");

    pub const MODULE_WEB_DIR: &str = "webroot";
    pub const MODULE_ACTION_SH: &str = "action.sh";
    pub const DISABLE_FILE_NAME: &str = "disable";
    pub const UPDATE_FILE_NAME: &str = "update";
    pub const REMOVE_FILE_NAME: &str = "remove";
    pub const MODULE_INIT_RC_DIR: &str = "initrc";
    pub const MODULE_PREINIT_DIR: &str = "preinit";
    pub const PREINIT_CONF: &str = "preinit.conf";
    // Written by installer.sh when customize.sh requests a hot install
    pub const HOT_INSTALL_MARKER: &str = ".ksu_hot_install";

    // Module config system
    path_fn!(module_config_dir, "/data/adb/ksu/module_configs/", "/data/adb/ko/module_configs/");
    pub const PERSIST_CONFIG_NAME: &str = "persist.config";
    pub const TEMP_CONFIG_NAME: &str = "tmp.config";

    // Metamodule support
    pub const METAMODULE_MOUNT_SCRIPT: &str = "metamount.sh";
    pub const METAMODULE_METAINSTALL_SCRIPT: &str = "metainstall.sh";
    pub const METAMODULE_METAUNINSTALL_SCRIPT: &str = "metauninstall.sh";

    /// Scratch directory shared by KoMount's overlay and bind staging engines.
    path_fn!(ko_mount_work_dir, "/data/adb/ksu/ko_mount/", "/data/adb/ko/ko_mount/");

    /// Kagami provider mount journal. Entries are scoped to one boot and carry
    /// the mount id so teardown never detaches a recycled path.
    path_fn!(ko_mount_kagami_journal, "/data/adb/ksu/ko_mount/kagami_mounts", "/data/adb/ko/ko_mount/kagami_mounts");

    // KoMount provider selection and runtime records. The paths intentionally
    // match OriginMount so upgrades retain the selected provider and diagnostics.
    /// Selected provider: `auto`, `overlay`, `bind`, `kagami`, `metamodule`,
    /// `zeromount`, `nomount`, or `off`.
    path_fn!(mount_mode_file, "/data/adb/ksu/mount_mode", "/data/adb/ko/mount_mode");
    path_fn!(mount_runtime, "/data/adb/ksu/mount_runtime", "/data/adb/ko/mount_runtime");
    path_fn!(mount_inflight, "/data/adb/ksu/mount_inflight", "/data/adb/ko/mount_inflight");
    path_fn!(mount_log, "/data/adb/ksu/log/mount.log", "/data/adb/ko/log/mount.log");
    pub const MOUNT_LOG_MAX_BYTES: u64 = 512 * 1024;

    // Built-in NoMount backend.
    path_fn!(nomount_runtime, "/data/adb/ksu/nomount_runtime", "/data/adb/ko/nomount_runtime");
    path_fn!(nomount_uids, "/data/adb/ksu/nomount_uids", "/data/adb/ko/nomount_uids");
    path_fn!(nomount_last_action, "/data/adb/ksu/nomount_last_action", "/data/adb/ko/nomount_last_action");
    path_fn!(nomount_load_attempt, "/data/adb/ksu/nomount_load_attempt", "/data/adb/ko/nomount_load_attempt");
    path_fn!(nomount_load_lock, "/data/adb/ksu/nomount_load.lock", "/data/adb/ko/nomount_load.lock");

    path_fn!(ksu_backup_dir, "/data/adb/ksu/", "/data/adb/ko/");
    pub const KSU_BACKUP_FILE_PREFIX: &str = "ko_backup_";
    pub const BACKUP_FILENAME: &str = "stock_image.sha1";
    pub const KSU_TEMP_BACKUP_DIR_NAME: &str = "boot_backup";

    pub const DEFAULT_PACKAGE_NAME: &str = env!("KSU_PACKAGE_NAME");

    path_fn!(umount_config_path, "/data/adb/ksu/.umount", "/data/adb/ko/.umount");

    /// Global hosts entries maintained by `ksud module hosts`. A module can
    /// mount or merge this file into /system/etc/hosts.
    path_fn!(hosts_file, "/data/adb/ksu/hosts", "/data/adb/ko/hosts");

    path_fn!(kozygisk_flag, "/data/adb/ksu/.dzg", "/data/adb/ko/.dzg");
    /// Flag used by the NyaZygisk-backed built-in. Renamed in place on the first
    /// KoZygisk start so an upgrade does not silently turn Zygisk off.
    path_fn!(legacy_kozygisk_flag, "/data/adb/ksu/.builtin_zygisk", "/data/adb/ko/.builtin_zygisk");
    /// Where ksud stages the built-in Zygisk binaries and its `module.prop`,
    /// the role `$MODDIR` plays for the standalone module.
    path_fn!(kozygisk_dir, "/data/adb/ksu/dzg/", "/data/adb/ko/dzg/");
    /// Staging directory the NyaZygisk-backed built-in used. Removed after the
    /// monitor it may still belong to has exited.
    path_fn!(legacy_kozygisk_dir, "/data/adb/ksu/zygisk/", "/data/adb/ko/zygisk/");
    /// The directory the tracer, daemon and injected library use at runtime.
    /// Must match `workDirectory` in KoZygisk's build.gradle.kts.
    pub const KOZYGISK_WORK_DIR: &str = "/data/system_de/kozygisk";
    /// Work directory of the NyaZygisk-backed built-in, kept only for migration
    /// and cleanup.
    pub const LEGACY_KOZYGISK_WORK_DIR: &str = "/data/system/nyazygisk";

    path_fn!(temporary_root_dir, "/data/adb/ksu/temporary-root", "/data/adb/ko/temporary-root");
    path_fn!(feature_config_path, "/data/adb/ksu/.feature_config", "/data/adb/ko/.feature_config");
    path_fn!(dynamic_manager_file, "/data/adb/ksu/.dynamic_managers", "/data/adb/ko/.dynamic_managers");
    path_fn!(bootloop_config_path, "/data/adb/ksu/.bootloop.json", "/data/adb/ko/.bootloop.json");
    path_fn!(bootloop_count_path, "/data/adb/ksu/.bootloop_count", "/data/adb/ko/.bootloop_count");
    path_fn!(bootloop_rescued_path, "/data/adb/ksu/.bootloop_rescued", "/data/adb/ko/.bootloop_rescued");
}

#[allow(unused)]
pub const VERSION_CODE: &str = env!("VERSION_CODE");
pub const VERSION_NAME: &str = env!("VERSION_NAME");
#[cfg(target_os = "android")]
pub const FULL_VERSION: &str = const_format::formatcp!(
    "{VERSION_NAME} (uapi: {})",
    crate::ksu_uapi::KERNEL_SU_UAPI_VERSION
);

#[cfg(target_os = "android")]
pub use android::*;
