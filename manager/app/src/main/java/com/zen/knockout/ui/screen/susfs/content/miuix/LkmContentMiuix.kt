package com.zen.knockout.ui.screen.susfs.content.miuix

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import com.zen.knockout.R
import com.zen.knockout.ui.component.miuix.AppCard
import top.yukonga.miuix.kmp.basic.Button
import top.yukonga.miuix.kmp.basic.Text
import top.yukonga.miuix.kmp.preference.ArrowPreference
import top.yukonga.miuix.kmp.preference.SwitchPreference
import top.yukonga.miuix.kmp.theme.MiuixTheme
import top.yukonga.miuix.kmp.theme.MiuixTheme.colorScheme

@Composable
internal fun LkmContentMiuix(
    implementation: String?,
    lkmLoaded: Boolean,
    autoLoadEnabled: Boolean,
    selectedKmi: String,
    busy: Boolean,
    arm64: Boolean,
    onLoad: () -> Unit,
    onUnload: () -> Unit,
    onAutoLoadChange: (Boolean) -> Unit,
    onSelectKmi: () -> Unit,
) {
    val unknown = stringResource(R.string.susfs_runtime_unknown)
    val kmiText = if (selectedKmi.isBlank()) {
        stringResource(R.string.susfs_lkm_kmi_unknown)
    } else {
        selectedKmi
    }
    AppCard(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = stringResource(R.string.susfs_lkm_title),
                style = MiuixTheme.textStyles.title4,
            )
            Text(
                text = stringResource(
                    if (lkmLoaded) R.string.susfs_lkm_loaded
                    else R.string.susfs_lkm_not_loaded
                ),
                style = MiuixTheme.textStyles.body2,
            )
            Text(
                text = stringResource(
                    R.string.susfs_lkm_implementation
                ) + ": " + (implementation ?: unknown),
                style = MiuixTheme.textStyles.body2,
                color = colorScheme.onSurfaceVariantSummary,
            )
        }
    }
    AppCard(modifier = Modifier.fillMaxWidth()) {
        SwitchPreference(
            title = stringResource(R.string.susfs_lkm_auto_load),
            summary = stringResource(
                if (arm64) R.string.susfs_lkm_auto_load_summary
                else R.string.susfs_lkm_not_arm64
            ),
            checked = autoLoadEnabled,
            enabled = !busy && arm64,
            onCheckedChange = onAutoLoadChange,
        )
        ArrowPreference(
            title = stringResource(R.string.susfs_lkm_kmi),
            summary = kmiText,
            onClick = { if (!busy && arm64) onSelectKmi() },
            enabled = !busy && arm64,
        )
    }
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Button(
            onClick = { if (!busy && arm64) onLoad() },
            modifier = Modifier.weight(1f),
        ) {
            Text(stringResource(R.string.susfs_lkm_load))
        }
        Button(
            onClick = { if (!busy && arm64 && lkmLoaded) onUnload() },
            modifier = Modifier.weight(1f),
        ) {
            Text(stringResource(R.string.susfs_lkm_unload))
        }
    }
    Text(
        text = stringResource(R.string.susfs_lkm_load_summary),
        style = MiuixTheme.textStyles.body2,
        color = colorScheme.onSurfaceVariantSummary,
        modifier = Modifier.padding(horizontal = 16.dp),
    )
}
