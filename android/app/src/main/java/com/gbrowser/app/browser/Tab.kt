package com.gbrowser.app.browser

import android.webkit.WebView
import androidx.webkit.ScriptHandler
import com.gbrowser.app.shields.Category
import java.util.concurrent.atomic.AtomicIntegerArray

class Tab(val id: Long, val webView: WebView) {
    @Volatile
    var url: String = ""
    var title: String = ""
    var progress: Int = 100
    var pendingUrl: String? = null
    var scriptHandle: ScriptHandler? = null
    val blocked = AtomicIntegerArray(Category.values().size)
    val upgraded = HashMap<String, String>()
    val httpAllowed = HashSet<String>()

    fun resetBlocked() {
        for (i in 0 until blocked.length()) blocked.set(i, 0)
    }

    fun blockedTotal(): Int {
        var n = 0
        for (i in 0 until blocked.length()) n += blocked.get(i)
        return n
    }
}
