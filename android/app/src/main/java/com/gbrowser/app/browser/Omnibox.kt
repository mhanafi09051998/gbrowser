package com.gbrowser.app.browser

import android.net.Uri

object Omnibox {
    const val NEW_TAB = "file:///android_asset/newtab.html"
    private const val SEARCH = "https://www.google.com/search?q="

    fun resolve(raw: String): String {
        val s = raw.trim()
        if (s.isEmpty()) return NEW_TAB
        val lower = s.lowercase()
        if (lower.startsWith("http://") || lower.startsWith("https://")) return s
        if (!s.contains(' ') && !s.contains("://") && looksLikeHost(s)) return "https://$s"
        return SEARCH + Uri.encode(s)
    }

    fun display(url: String): String = if (url == NEW_TAB || url == "about:blank") "" else url

    private fun looksLikeHost(s: String): Boolean {
        val host = s.substringBefore('/').substringBefore('?').substringBefore(':')
        if (host.equals("localhost", ignoreCase = true)) return true
        if (!host.contains('.') || host.startsWith('.') || host.endsWith('.')) return false
        return host.all { it.isLetterOrDigit() || it == '.' || it == '-' }
    }
}
