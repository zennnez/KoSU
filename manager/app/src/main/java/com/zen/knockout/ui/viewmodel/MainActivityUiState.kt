package com.zen.knockout.ui.viewmodel

import androidx.compose.runtime.Immutable
import com.zen.knockout.ui.UiMode
import com.zen.knockout.ui.theme.AppSettings

@Immutable
data class MainActivityUiState(
    val appSettings: AppSettings,
    val pageScale: Float,
    val enableBlur: Boolean,
    val enableProgressiveBlur: Boolean,
    val enableFloatingBottomBar: Boolean,
    val enableFloatingBottomBarBlur: Boolean,
    val enableNavigationBadge: Boolean,
    val enableSwipeDismiss: Boolean,
    val pagerInterceptionMode: Int,
    val moduleDescriptionMaxLines: Int = 4,
    
    val customBackgroundUri: String = "",
    val customBackgroundUpdatedAt: Long = 0L,
    val cardBackgroundAlphaPercent: Int = 60,
    val customBackgroundBlurPercent: Int = 50,
    val customBackgroundScrimPercent: Int = -35,
    
    val keyColorOverride: Int? = null,
    val uiMode: UiMode,
    val customTexts: Map<String, String> = emptyMap(),
)
