package com.zen.knockout.ui.screen.komount

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.ui.res.stringResource
import com.zen.knockout.R
import com.zen.knockout.data.mount.KoMountMode

@Immutable
data class KoMountActions(
    val onBack: () -> Unit = {},
    val onRefresh: () -> Unit = {},
    val onModeChange: (KoMountMode) -> Unit = {},
    val onMountNow: () -> Unit = {},
    val onSaveUids: (String) -> Unit = {},
    val onIsolatedChange: (Boolean) -> Unit = {},
    val onClearRules: () -> Unit = {},
)

@Composable
fun koMountModeLabel(mode: KoMountMode): String = stringResource(
    when (mode) {
        KoMountMode.Auto -> R.string.ko_mount_mode_auto
        KoMountMode.OverlayFs -> R.string.ko_mount_mode_overlay
        KoMountMode.BindMount -> R.string.ko_mount_mode_bind
        KoMountMode.Kagami -> R.string.ko_mount_mode_kagami
        KoMountMode.Metamodule -> R.string.ko_mount_mode_metamodule
        KoMountMode.ZeroMount -> R.string.ko_mount_mode_zeromount
        KoMountMode.NoMount -> R.string.ko_mount_mode_nomount
        KoMountMode.Off -> R.string.ko_mount_mode_off
    }
)

@Composable
fun koMountProviderLabel(provider: String): String = when (provider) {
    "overlay" -> stringResource(R.string.ko_mount_mode_overlay)
    "bind" -> stringResource(R.string.ko_mount_mode_bind)
    "kagami" -> stringResource(R.string.ko_mount_mode_kagami)
    "metamodule" -> stringResource(R.string.ko_mount_mode_metamodule)
    "zeromount" -> stringResource(R.string.ko_mount_mode_zeromount)
    "nomount" -> stringResource(R.string.ko_mount_mode_nomount)
    "none" -> stringResource(R.string.ko_mount_mode_off)
    else -> provider.ifBlank { stringResource(R.string.ko_mount_unavailable) }
}
