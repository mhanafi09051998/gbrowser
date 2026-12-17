package com.gbrowser.app.browser

import android.net.Uri

object Https {
    fun isLocal(host: String): Boolean {
        val h = host.lowercase()
        if (h == "localhost" || h.endsWith(".local") || h.endsWith(".localhost")) return true
        if (h.startsWith("10.") || h.startsWith("127.") || h.startsWith("192.168.")) return true
        if (h.startsWith("172.")) {
            val second = h.split('.').getOrNull(1)?.toIntOrNull()
            if (second != null && second in 16..31) return true
        }
        return h.contains(':')
    }

    fun upgrade(url: String): String? {
        val uri = Uri.parse(url)
        val host = uri.host ?: return null
        if (uri.scheme != "http" || uri.port != -1 || isLocal(host)) return null
        return uri.buildUpon().scheme("https").build().toString()
    }
}
