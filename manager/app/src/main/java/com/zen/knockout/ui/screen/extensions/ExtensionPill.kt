package com.zen.knockout.ui.screen.extensions

import androidx.annotation.StringRes
import com.zen.knockout.R
import com.zen.knockout.ui.util.ExtensionId
import com.zen.knockout.ui.util.ExtensionState


internal enum class ExtensionPill(@StringRes val labelRes: Int) {
    Unsupported(R.string.extension_status_unsupported_short),
    NotLoaded(R.string.extension_status_not_loaded),
    Forced(R.string.extension_status_forced),
    Managed(R.string.extension_status_managed),
    Enabled(R.string.config_status_applied),
    Disabled(R.string.extension_status_disabled),
    Supported(R.string.extension_status_supported),
}

internal fun pillFor(state: ExtensionState): ExtensionPill = when {
    !state.supported && state.id == ExtensionId.SuSFS.id -> ExtensionPill.NotLoaded
    !state.supported -> ExtensionPill.Unsupported
    state.forced -> ExtensionPill.Forced
    state.managed -> ExtensionPill.Managed
    !state.sticky -> ExtensionPill.Supported
    state.value != 0L -> ExtensionPill.Enabled
    else -> ExtensionPill.Disabled
}
