package com.gbrowser.app.update

import android.os.Handler
import android.os.Looper
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

object UpdateChecker {
    private const val REPO = "mhanafi09051998/gbrowser"
    private const val API = "https://api.github.com/repos/$REPO/releases/latest"
    const val RELEASES_PAGE = "https://github.com/$REPO/releases/latest"

    data class Info(val version: String, val apkUrl: String?)

    fun check(onResult: (Info?) -> Unit) {
        val main = Handler(Looper.getMainLooper())
        thread(name = "update-check", isDaemon = true) {
            val info = try {
                fetch()
            } catch (_: Exception) {
                null
            }
            main.post { onResult(info) }
        }
    }

    private fun fetch(): Info? {
        val conn = URL(API).openConnection() as HttpURLConnection
        try {
            conn.connectTimeout = 15000
            conn.readTimeout = 15000
            conn.setRequestProperty("Accept", "application/vnd.github+json")
            conn.setRequestProperty("User-Agent", "GBrowser-Android")
            if (conn.responseCode != 200) return null
            val json = JSONObject(conn.inputStream.bufferedReader().use { it.readText() })
            val version = json.getString("tag_name").trimStart('v', 'V')
            var apk: String? = null
            val assets = json.optJSONArray("assets")
            if (assets != null) {
                for (i in 0 until assets.length()) {
                    val a = assets.getJSONObject(i)
                    val url = a.optString("browser_download_url")
                    if (a.optString("name").endsWith("-android.apk") && url.startsWith("https://github.com/$REPO/")) {
                        apk = url
                        break
                    }
                }
            }
            return Info(version, apk)
        } finally {
            conn.disconnect()
        }
    }

    fun isNewer(latest: String, current: String): Boolean {
        val a = parts(latest)
        val b = parts(current)
        for (i in 0 until maxOf(a.size, b.size)) {
            val x = a.getOrElse(i) { 0 }
            val y = b.getOrElse(i) { 0 }
            if (x != y) return x > y
        }
        return false
    }

    private fun parts(v: String): List<Int> =
        v.split('.', '-').map { it.takeWhile(Char::isDigit).toIntOrNull() ?: 0 }
}
