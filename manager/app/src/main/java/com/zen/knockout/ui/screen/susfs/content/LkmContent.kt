package com.zen.knockout.ui.screen.susfs.content

import android.os.Build
import android.widget.Toast
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import com.zen.knockout.R
import com.zen.knockout.ui.LocalUiMode
import com.zen.knockout.ui.UiMode
import com.zen.knockout.ui.component.choosekmidialog.ChooseKmiDialog
import com.zen.knockout.ui.screen.susfs.content.material.LkmContentMaterial
import com.zen.knockout.ui.screen.susfs.content.miuix.LkmContentMiuix
import com.zen.knockout.ui.util.loadSusfsGuardLkm
import com.zen.knockout.ui.util.setSusfsAutoLoadEnabled
import com.zen.knockout.ui.util.unloadSusfsGuardLkm
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

private enum class KmiRequest { LOAD, AUTO_LOAD }

@Composable
fun LkmContent(
    implementation: String?,
    lkmLoaded: Boolean,
    autoLoadEnabled: Boolean,
    detectedKmi: String,
    onRefresh: () -> Unit,
) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var busy by remember { mutableStateOf(false) }
    var selectedKmi by remember(detectedKmi) { mutableStateOf(detectedKmi) }
    var showKmiDialog by remember { mutableStateOf(false) }
    var pendingRequest by remember { mutableStateOf(KmiRequest.LOAD) }
    val arm64 = remember { Build.SUPPORTED_64_BIT_ABIS.any { it == "arm64-v8a" } }

    fun toast(resId: Int) {
        Toast.makeText(context, resId, Toast.LENGTH_LONG).show()
    }

    fun doLoad(kmi: String?) {
        if (busy) return
        busy = true
        scope.launch {
            val loaded = withContext(Dispatchers.IO) {
                runCatching { loadSusfsGuardLkm(kmi?.takeIf { it.isNotBlank() }) }
                    .getOrDefault(false)
            }
            busy = false
            toast(if (loaded) R.string.susfs_lkm_load_success else R.string.susfs_lkm_load_failed)
            onRefresh()
        }
    }

    fun doUnload() {
        if (busy) return
        busy = true
        scope.launch {
            val unloaded = withContext(Dispatchers.IO) {
                runCatching { unloadSusfsGuardLkm() }.getOrDefault(false)
            }
            busy = false
            toast(
                if (unloaded) R.string.susfs_lkm_unload_success
                else R.string.susfs_lkm_unload_failed
            )
            onRefresh()
        }
    }

    fun doAutoLoad(enabled: Boolean, kmi: String?) {
        if (busy) return
        busy = true
        scope.launch {
            val updated = withContext(Dispatchers.IO) {
                runCatching {
                    setSusfsAutoLoadEnabled(enabled, kmi?.takeIf { it.isNotBlank() })
                }.getOrDefault(false)
            }
            busy = false
            toast(
                when {
                    !updated -> R.string.susfs_lkm_auto_load_failed
                    enabled -> R.string.susfs_lkm_auto_load_enabled
                    else -> R.string.susfs_lkm_auto_load_disabled
                }
            )
            onRefresh()
        }
    }

    fun requestKmi(request: KmiRequest) {
        val kmi = selectedKmi.trim()
        if (kmi.isBlank()) {
            pendingRequest = request
            showKmiDialog = true
        } else {
            when (request) {
                KmiRequest.LOAD -> doLoad(kmi)
                KmiRequest.AUTO_LOAD -> doAutoLoad(true, kmi)
            }
        }
    }

    val onAutoLoadChange: (Boolean) -> Unit = { enabled ->
        if (enabled) requestKmi(KmiRequest.AUTO_LOAD) else doAutoLoad(false, null)
    }
    val onSelectKmi: () -> Unit = {
        pendingRequest = KmiRequest.LOAD
        showKmiDialog = true
    }
    val onLoad: () -> Unit = { requestKmi(KmiRequest.LOAD) }

    when (LocalUiMode.current) {
        UiMode.Material -> LkmContentMaterial(
            implementation = implementation,
            lkmLoaded = lkmLoaded,
            autoLoadEnabled = autoLoadEnabled,
            selectedKmi = selectedKmi,
            busy = busy,
            arm64 = arm64,
            onLoad = onLoad,
            onUnload = { doUnload() },
            onAutoLoadChange = onAutoLoadChange,
            onSelectKmi = onSelectKmi,
        )
        UiMode.Miuix -> LkmContentMiuix(
            implementation = implementation,
            lkmLoaded = lkmLoaded,
            autoLoadEnabled = autoLoadEnabled,
            selectedKmi = selectedKmi,
            busy = busy,
            arm64 = arm64,
            onLoad = onLoad,
            onUnload = { doUnload() },
            onAutoLoadChange = onAutoLoadChange,
            onSelectKmi = onSelectKmi,
        )
    }

    ChooseKmiDialog(
        show = showKmiDialog,
        onDismissRequest = { showKmiDialog = false },
        onSelected = { chosen ->
            if (chosen != null) {
                selectedKmi = chosen
                when (pendingRequest) {
                    KmiRequest.LOAD -> doLoad(chosen)
                    KmiRequest.AUTO_LOAD -> doAutoLoad(true, chosen)
                }
            }
        },
    )
}
