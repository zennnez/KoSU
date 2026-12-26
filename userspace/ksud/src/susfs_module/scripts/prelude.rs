//! Shared prelude emitted at the top of every generated script.

use crate::susfs_module::consts::log_dir;

/// Emit the `LOG_DIR`/`LOG_FILE` setup + a shell-side `get_current_time`
/// helper. The shell-side helper is independent of the Rust one in
/// [`crate::susfs_module::consts`]; the script needs it at runtime.
pub fn log_setup(log_file_name: &str) -> String {
    let dir = log_dir();
    format!(
        r#"LOG_DIR="{dir}"
LOG_FILE="$LOG_DIR/{log_file_name}"

mkdir -p "$LOG_DIR"

get_current_time() {{
    date '+%Y-%m-%d %H:%M:%S'
}}
"#,
    )
}

/// Bail out if active ksud binary is missing — every script depends on it.
pub fn binary_check() -> String {
    r#"# 检查ksud是否存在
KSUD_BIN="/data/adb/ksud"
[ -f /data/adb/.ko_private_paths ] && KSUD_BIN="/data/adb/.ko"
if [ ! -f "$KSUD_BIN" ]; then
    echo "$(get_current_time): ksud未找到: $KSUD_BIN" >> "$LOG_FILE"
    exit 1
fi
"#
    .to_string()
}
