package com.zen.knockout.ui.screen.susfs.content.material

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import com.zen.knockout.R
import com.zen.knockout.ui.component.material.SegmentedColumn
import com.zen.knockout.ui.component.material.SegmentedListItem
import com.zen.knockout.ui.component.material.SegmentedSwitchItem

@Composable
internal fun LkmContentMaterial(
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
    SegmentedColumn(
        content = listOf(
            {
                SegmentedListItem(
                    headlineContent = {
                        Text(
                            text = stringResource(R.string.susfs_lkm_status),
                            fontWeight = FontWeight.SemiBold,
                        )
                    },
                    supportingContent = {
                        Text(
                            stringResource(
                                if (lkmLoaded) R.string.susfs_lkm_loaded
                                else R.string.susfs_lkm_not_loaded
                            )
                        )
                    },
                )
            },
            {
                SegmentedListItem(
                    headlineContent = {
                        Text(
                            text = stringResource(R.string.susfs_lkm_implementation),
                            fontWeight = FontWeight.SemiBold,
                        )
                    },
                    supportingContent = { Text(implementation ?: unknown) },
                )
            },
            {
                SegmentedListItem(
                    onClick = if (arm64) onSelectKmi else null,
                    enabled = !busy && arm64,
                    headlineContent = {
                        Text(
                            text = stringResource(R.string.susfs_lkm_kmi),
                            fontWeight = FontWeight.SemiBold,
                        )
                    },
                    supportingContent = {
                        Text(kmiText)
                    },
                )
            },
            {
                SegmentedSwitchItem(
                    title = stringResource(R.string.susfs_lkm_auto_load),
                    summary = stringResource(
                        if (arm64) R.string.susfs_lkm_auto_load_summary
                        else R.string.susfs_lkm_not_arm64
                    ),
                    checked = autoLoadEnabled,
                    enabled = !busy && arm64,
                    onCheckedChange = onAutoLoadChange,
                )
            },
        ),
    )
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Button(
            onClick = onLoad,
            enabled = !busy && arm64,
            modifier = Modifier.weight(1f),
        ) {
            Text(stringResource(R.string.susfs_lkm_load))
        }
        OutlinedButton(
            onClick = onUnload,
            enabled = !busy && arm64 && lkmLoaded,
            modifier = Modifier.weight(1f),
        ) {
            Text(stringResource(R.string.susfs_lkm_unload))
        }
    }
    Text(
        text = stringResource(R.string.susfs_lkm_load_summary),
        style = MaterialTheme.typography.bodySmall,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
    )
}
