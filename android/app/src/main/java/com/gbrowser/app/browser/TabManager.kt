package com.gbrowser.app.browser

import android.annotation.SuppressLint
import android.content.Context
import android.content.SharedPreferences
import android.os.Build
import android.view.ViewGroup
import android.webkit.CookieManager
import android.webkit.WebSettings
import android.webkit.WebView
import android.widget.FrameLayout
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import com.gbrowser.app.shields.FingerprintScript
import com.gbrowser.app.shields.ShieldsPrefs
import org.json.JSONArray

class TabManager(
    private val ctx: Context,
    private val shields: ShieldsPrefs,
    private val host: BrowserHost,
    private val container: FrameLayout,
) {
    val tabs = ArrayList<Tab>()
    var current: Tab? = null
        private set
    private var nextId = 1L

    fun newTab(url: String? = null, select: Boolean = true): Tab {
        val tab = Tab(nextId++, WebView(ctx))
        configure(tab)
        tabs.add(tab)
        if (select) {
            select(tab)
            tab.webView.loadUrl(url ?: Omnibox.NEW_TAB)
        } else {
            tab.pendingUrl = url ?: Omnibox.NEW_TAB
        }
        host.onTabsChanged()
        return tab
    }

    fun select(tab: Tab) {
        current?.webView?.let {
            it.onPause()
            container.removeView(it)
        }
        current = tab
        container.addView(
            tab.webView,
            FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT),
        )
        tab.webView.onResume()
        tab.pendingUrl?.let {
            tab.pendingUrl = null
            tab.webView.loadUrl(it)
        }
        host.onTabChanged(tab)
        host.onTabsChanged()
    }

    fun close(tab: Tab) {
        val idx = tabs.indexOf(tab)
        if (idx < 0) return
        tabs.removeAt(idx)
        val wasCurrent = tab === current
        if (wasCurrent) {
            container.removeView(tab.webView)
            current = null
        }
        tab.scriptHandle?.remove()
        tab.webView.destroy()
        if (tabs.isEmpty()) {
            newTab()
        } else if (wasCurrent) {
            select(tabs[minOf(idx, tabs.size - 1)])
        }
        host.onTabsChanged()
    }

    @SuppressLint("SetJavaScriptEnabled")
    private fun configure(tab: Tab) {
        val wv = tab.webView
        val s = wv.settings
        s.javaScriptEnabled = true
        s.domStorageEnabled = true
        s.allowContentAccess = false
        s.allowFileAccess = true
        s.mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
        s.builtInZoomControls = true
        s.displayZoomControls = false
        s.setSupportZoom(true)
        s.useWideViewPort = true
        s.loadWithOverviewMode = true
        s.mediaPlaybackRequiresUserGesture = true
        s.javaScriptCanOpenWindowsAutomatically = false
        s.setSupportMultipleWindows(false)
        if (Build.VERSION.SDK_INT >= 26) s.setSafeBrowsingEnabled(true)
        CookieManager.getInstance().setAcceptThirdPartyCookies(wv, false)
        wv.webViewClient = BrowserClient(ctx, tab, host, shields)
        wv.webChromeClient = BrowserChromeClient(tab, host)
        wv.setDownloadListener { url, ua, cd, mime, _ -> host.onDownload(url, ua, cd, mime) }
        refreshScript(tab)
    }

    fun refreshScript(tab: Tab) {
        tab.scriptHandle?.remove()
        tab.scriptHandle = null
        if (!shields.enabled || !shields.fingerprint) return
        if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
            tab.scriptHandle = WebViewCompat.addDocumentStartJavaScript(
                tab.webView,
                FingerprintScript.build(ctx, shields),
                setOf("*"),
            )
        }
    }

    fun refreshAllScripts() {
        tabs.forEach { refreshScript(it) }
    }

    fun save(prefs: SharedPreferences) {
        val urls = JSONArray()
        for (t in tabs) urls.put(t.pendingUrl ?: t.url.ifEmpty { Omnibox.NEW_TAB })
        prefs.edit().putString("urls", urls.toString()).putInt("current", tabs.indexOf(current)).apply()
    }

    fun restore(prefs: SharedPreferences) {
        try {
            val arr = JSONArray(prefs.getString("urls", "[]"))
            val cur = prefs.getInt("current", 0).coerceIn(0, maxOf(arr.length() - 1, 0))
            for (i in 0 until arr.length()) newTab(arr.getString(i), select = i == cur)
        } catch (_: Exception) {
        }
    }

    fun destroyAll() {
        tabs.toList().forEach {
            it.scriptHandle?.remove()
            container.removeView(it.webView)
            it.webView.destroy()
        }
        tabs.clear()
        current = null
    }
}
