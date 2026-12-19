package com.zen.knockout.ui.screen.komount

import android.widget.Toast
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.ui.platform.LocalContext
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.zen.knockout.ui.LocalUiMode
import com.zen.knockout.ui.UiMode
import com.zen.knockout.ui.navigation3.LocalNavigator
import com.zen.knockout.ui.viewmodel.KoMountViewModel

@Composable
fun KoMountScreen() {
    val viewModel = viewModel<KoMountViewModel>()
    val state by viewModel.state.collectAsStateWithLifecycle()
    val navigator = LocalNavigator.current
    val context = LocalContext.current

    LaunchedEffect(viewModel) {
        viewModel.events.collect { message ->
            Toast.makeText(context, message, Toast.LENGTH_SHORT).show()
        }
    }

    val actions = KoMountActions(
        onBack = { navigator.pop() },
        onRefresh = { viewModel.refresh(showLoading = true) },
        onModeChange = viewModel::setMode,
        onMountNow = viewModel::mountNow,
        onSaveUids = viewModel::setUids,
        onIsolatedChange = viewModel::setIsolated,
        onClearRules = viewModel::clearRules,
    )

    when (LocalUiMode.current) {
        UiMode.Material -> KoMountMaterial(state = state, actions = actions)
        UiMode.Miuix -> KoMountMiuix(state = state, actions = actions)
    }
}
