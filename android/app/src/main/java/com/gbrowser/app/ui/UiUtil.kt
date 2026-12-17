package com.gbrowser.app.ui

import android.content.Context
import android.graphics.Color
import android.util.TypedValue
import com.google.android.material.color.MaterialColors

fun Context.dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

fun Context.onSurfaceColor(): Int =
    MaterialColors.getColor(this, com.google.android.material.R.attr.colorOnSurface, Color.BLACK)

fun Context.selectableBackground(): Int {
    val tv = TypedValue()
    theme.resolveAttribute(android.R.attr.selectableItemBackground, tv, true)
    return tv.resourceId
}
