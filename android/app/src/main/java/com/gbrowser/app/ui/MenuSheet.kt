package com.gbrowser.app.ui

import android.app.Activity
import android.view.Gravity
import android.view.View
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import com.google.android.material.bottomsheet.BottomSheetDialog

class MenuActions(
    val newTab: () -> Unit,
    val showTabs: () -> Unit,
    val showBookmarks: () -> Unit,
    val showHistory: () -> Unit,
    val openDownloads: () -> Unit,
    val toggleBookmark: () -> Unit,
    val isBookmarked: () -> Boolean,
    val find: () -> Unit,
    val zoom: (Int) -> Int,
    val currentZoom: () -> Int,
    val clearData: () -> Unit,
    val shields: () -> Unit,
    val print: () -> Unit,
    val checkUpdates: () -> Unit,
    val about: () -> Unit,
    val exit: () -> Unit,
)

class MenuSheet(private val a: Activity, private val actions: MenuActions) {
    fun show() {
        val dialog = BottomSheetDialog(a)
        val col = LinearLayout(a)
        col.orientation = LinearLayout.VERTICAL
        col.setPadding(0, a.dp(8), 0, a.dp(16))

        fun item(label: String, action: () -> Unit) {
            col.addView(row(label) {
                dialog.dismiss()
                action()
            })
        }

        item("New tab") { actions.newTab() }
        item("Tabs") { actions.showTabs() }
        item("Shields") { actions.shields() }
        item(if (actions.isBookmarked()) "Remove bookmark" else "Add bookmark") { actions.toggleBookmark() }
        item("Bookmarks") { actions.showBookmarks() }
        item("History") { actions.showHistory() }
        item("Downloads") { actions.openDownloads() }
        col.addView(zoomRow())
        item("Find in page") { actions.find() }
        item("Print") { actions.print() }
        item("Delete browsing data") { actions.clearData() }
        item("Check for updates") { actions.checkUpdates() }
        item("About GBrowser") { actions.about() }
        item("Exit") { actions.exit() }

        val scroll = ScrollView(a)
        scroll.addView(col)
        dialog.setContentView(scroll)
        dialog.show()
    }

    private fun row(label: String, onClick: () -> Unit): TextView {
        val tv = TextView(a)
        tv.text = label
        tv.textSize = 16f
        tv.setTextColor(a.onSurfaceColor())
        tv.setPadding(a.dp(24), a.dp(14), a.dp(24), a.dp(14))
        tv.setBackgroundResource(a.selectableBackground())
        tv.setOnClickListener { onClick() }
        return tv
    }

    private fun zoomRow(): View {
        val line = LinearLayout(a)
        line.orientation = LinearLayout.HORIZONTAL
        line.gravity = Gravity.CENTER_VERTICAL
        val label = row("Zoom") {}
        val pct = row("${actions.currentZoom()}%") {}
        val minus = row("-") { pct.text = "${actions.zoom(-10)}%" }
        val plus = row("+") { pct.text = "${actions.zoom(10)}%" }
        val lp = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f)
        line.addView(label, lp)
        line.addView(minus)
        line.addView(pct)
        line.addView(plus)
        return line
    }
}
