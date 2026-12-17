package com.gbrowser.app.ui

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.print.PrintAttributes
import android.print.PrintManager
import android.webkit.CookieManager
import android.webkit.WebStorage
import android.widget.Toast
import androidx.core.net.toUri
import com.gbrowser.app.BuildConfig
import com.gbrowser.app.browser.Tab
import com.gbrowser.app.browser.TabManager
import com.gbrowser.app.data.EntryStore
import com.gbrowser.app.shields.ShieldsPrefs
import com.gbrowser.app.update.UpdateChecker
import com.google.android.material.dialog.MaterialAlertDialogBuilder

object PageTools {
    fun print(a: Activity, t: Tab) {
        val pm = a.getSystemService(Context.PRINT_SERVICE) as PrintManager
        val name = t.title.ifBlank { "GBrowser page" }
        pm.print(name, t.webView.createPrintDocumentAdapter(name), PrintAttributes.Builder().build())
    }

    fun clearBrowsingData(a: Activity, tabs: TabManager, history: EntryStore) {
        history.clear()
        tabs.tabs.forEach {
            it.webView.clearCache(true)
            it.webView.clearHistory()
            it.webView.clearFormData()
        }
        CookieManager.getInstance().removeAllCookies(null)
        WebStorage.getInstance().deleteAllData()
        Toast.makeText(a, "Browsing data deleted", Toast.LENGTH_SHORT).show()
    }

    fun autoCheckUpdates(a: Activity, shields: ShieldsPrefs) {
        val day = 24L * 60 * 60 * 1000
        if (System.currentTimeMillis() - shields.lastUpdateCheck < day) return
        checkUpdates(a, shields, false)
    }

    fun checkUpdates(a: Activity, shields: ShieldsPrefs, manual: Boolean) {
        UpdateChecker.check { info ->
            if (a.isFinishing || a.isDestroyed) return@check
            if (info == null) {
                if (manual) toast(a, "Could not check for updates")
                return@check
            }
            shields.lastUpdateCheck = System.currentTimeMillis()
            when {
                UpdateChecker.isNewer(info.version, BuildConfig.VERSION_NAME) ->
                    MaterialAlertDialogBuilder(a).setTitle("Update available")
                        .setMessage("GBrowser ${info.version} is available (you have ${BuildConfig.VERSION_NAME}).")
                        .setPositiveButton("Download") { _, _ ->
                            val url = info.apkUrl ?: UpdateChecker.RELEASES_PAGE
                            a.startActivity(Intent(Intent.ACTION_VIEW, url.toUri()))
                        }
                        .setNegativeButton("Later", null).show()
                manual -> toast(a, "GBrowser is up to date")
            }
        }
    }

    private fun toast(a: Activity, msg: String) = Toast.makeText(a, msg, Toast.LENGTH_SHORT).show()
}
