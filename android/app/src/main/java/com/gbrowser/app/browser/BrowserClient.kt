package com.gbrowser.app.browser

import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.net.Uri
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.webkit.WebViewFeature
import com.gbrowser.app.shields.FingerprintScript
import com.gbrowser.app.shields.HostBlocker
import com.gbrowser.app.shields.ShieldsPrefs
import java.io.ByteArrayInputStream

class BrowserClient(
    private val ctx: Context,
    private val tab: Tab,
    private val host: BrowserHost,
    private val shields: ShieldsPrefs,
) : WebViewClient() {

    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
        val uri = request.url
        return when (uri.scheme) {
            "https" -> false
            "http" -> upgradeIfNeeded(view, request)
            "file" -> !uri.toString().startsWith("file:///android_asset/")
            "mailto", "tel" -> {
                openExternal(uri)
                true
            }
            else -> true
        }
    }

    private fun upgradeIfNeeded(view: WebView, request: WebResourceRequest): Boolean {
        if (!request.isForMainFrame || !shields.httpsOnly) return false
        val uri = request.url
        val h = uri.host ?: return false
        if (shields.isSiteOff(h) || tab.httpAllowed.contains(h)) return false
        val secure = Https.upgrade(uri.toString()) ?: return false
        tab.upgraded[h] = uri.toString()
        view.loadUrl(secure)
        return true
    }

    private fun openExternal(uri: Uri) {
        try {
            ctx.startActivity(Intent(Intent.ACTION_VIEW, uri))
        } catch (_: Exception) {
        }
    }

    override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
        val uri = request.url
        if (uri.scheme != "http" && uri.scheme != "https") return null
        val reqHost = uri.host ?: return null
        val pageHost = Uri.parse(tab.url).host
        if (!shields.enabled || shields.isSiteOff(pageHost) || shields.isSiteOff(reqHost)) return null
        val cat = HostBlocker.match(reqHost, pageHost, request.isForMainFrame) ?: return null
        tab.blocked.incrementAndGet(cat.ordinal)
        shields.addBlocked()
        view.post { host.onBlocked(tab, cat) }
        if (request.isForMainFrame) return blockedPage(reqHost)
        return WebResourceResponse("text/plain", "utf-8", 403, "Blocked", emptyMap(), ByteArrayInputStream(ByteArray(0)))
    }

    private fun blockedPage(h: String): WebResourceResponse {
        val safe = h.filter { it.isLetterOrDigit() || it == '.' || it == '-' }
        val html = "<html><head><meta name='viewport' content='width=device-width,initial-scale=1'></head>" +
            "<body style='font-family:sans-serif;padding:32px'><h2>Blocked by GBrowser Shields</h2>" +
            "<p>$safe is known for malware or phishing.</p></body></html>"
        return WebResourceResponse(
            "text/html", "utf-8", 403, "Blocked", emptyMap(),
            ByteArrayInputStream(html.toByteArray(Charsets.UTF_8)),
        )
    }

    override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) {
        tab.url = url
        tab.resetBlocked()
        if (shields.enabled && shields.fingerprint &&
            !WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)
        ) {
            view.evaluateJavascript(FingerprintScript.build(ctx, shields), null)
        }
        host.onTabChanged(tab)
    }

    override fun onPageFinished(view: WebView, url: String) {
        tab.url = url
        tab.title = view.title.orEmpty()
        host.onPageDone(tab)
        host.onTabChanged(tab)
    }

    override fun doUpdateVisitedHistory(view: WebView, url: String, isReload: Boolean) {
        tab.url = url
        host.onTabChanged(tab)
    }

    override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) {
        if (!request.isForMainFrame) return
        val h = request.url.host ?: return
        val original = tab.upgraded.remove(h) ?: return
        if (request.url.scheme == "https") host.askHttpFallback(tab, original)
    }
}

class BrowserChromeClient(private val tab: Tab, private val host: BrowserHost) : WebChromeClient() {
    override fun onProgressChanged(view: WebView, newProgress: Int) {
        tab.progress = newProgress
        host.onProgress(tab, newProgress)
    }

    override fun onReceivedTitle(view: WebView, title: String?) {
        tab.title = title.orEmpty()
        host.onTabChanged(tab)
    }
}

