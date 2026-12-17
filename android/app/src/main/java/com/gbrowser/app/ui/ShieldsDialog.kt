package com.gbrowser.app.ui

import android.app.Activity
import android.net.Uri
import android.text.format.DateUtils
import android.view.LayoutInflater
import android.widget.TextView
import com.gbrowser.app.R
import com.gbrowser.app.browser.Tab
import com.gbrowser.app.browser.TabManager
import com.gbrowser.app.shields.Category
import com.gbrowser.app.shields.HostBlocker
import com.gbrowser.app.shields.ShieldsPrefs
import com.google.android.material.dialog.MaterialAlertDialogBuilder
import com.google.android.material.switchmaterial.SwitchMaterial

object ShieldsDialog {
    fun show(a: Activity, prefs: ShieldsPrefs, manager: TabManager, tab: Tab) {
        val v = LayoutInflater.from(a).inflate(R.layout.dialog_shields, null)
        val host = Uri.parse(tab.url).host
        var changed = false

        v.findViewById<TextView>(R.id.shieldsSite).text = host ?: "This page"
        val counts = Category.values().joinToString("   ") { "${it.label}: ${tab.blocked.get(it.ordinal)}" }
        v.findViewById<TextView>(R.id.shieldsCounts).text =
            "Blocked on this page: ${tab.blockedTotal()}\n$counts\nTotal blocked: ${prefs.totalBlocked()}"

        val swSite = v.findViewById<SwitchMaterial>(R.id.swSite)
        swSite.isChecked = !prefs.isSiteOff(host)
        swSite.isEnabled = host != null
        swSite.setOnCheckedChangeListener { _, on ->
            if (host != null) prefs.setSiteOff(host, !on)
            manager.refreshAllScripts()
            changed = true
        }

        val swGlobal = v.findViewById<SwitchMaterial>(R.id.swGlobal)
        swGlobal.isChecked = prefs.enabled
        swGlobal.setOnCheckedChangeListener { _, on ->
            prefs.enabled = on
            manager.refreshAllScripts()
            changed = true
        }

        val swHttps = v.findViewById<SwitchMaterial>(R.id.swHttps)
        swHttps.isChecked = prefs.httpsOnly
        swHttps.setOnCheckedChangeListener { _, on -> prefs.httpsOnly = on }

        val swFp = v.findViewById<SwitchMaterial>(R.id.swFingerprint)
        swFp.isChecked = prefs.fingerprint
        swFp.setOnCheckedChangeListener { _, on ->
            prefs.fingerprint = on
            manager.refreshAllScripts()
            changed = true
        }

        val updated = if (prefs.lastFilterUpdate == 0L) "not yet downloaded" else
            DateUtils.getRelativeTimeSpanString(prefs.lastFilterUpdate).toString()
        v.findViewById<TextView>(R.id.shieldsInfo).text =
            "Filter lists: ${HostBlocker.size()} hosts, updated $updated.\n" +
                "Third-party cookies are always blocked. Safe Browsing is on."

        MaterialAlertDialogBuilder(a).setTitle("Shields").setView(v)
            .setPositiveButton("Done") { _, _ -> if (changed) tab.webView.reload() }
            .show()
    }
}
