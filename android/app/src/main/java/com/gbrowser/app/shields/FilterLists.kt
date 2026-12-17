package com.gbrowser.app.shields

import android.content.Context
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.util.EnumMap
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.concurrent.thread

object FilterLists {
    private class Source(val file: String, val url: String, val category: Category, val hostsFormat: Boolean)

    private val sources = listOf(
        Source("easylist.txt", "https://easylist.to/easylist/easylist.txt", Category.ADS, false),
        Source("easyprivacy.txt", "https://easylist.to/easylist/easyprivacy.txt", Category.TRACKERS, false),
        Source("ublock.txt", "https://ublockorigin.github.io/uAssets/filters/filters.txt", Category.ADS, false),
        Source("badware.txt", "https://ublockorigin.github.io/uAssets/filters/badware.txt", Category.MALWARE, false),
        Source(
            "peterlowe.txt",
            "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=hosts&showintro=0&mimetype=plaintext",
            Category.ADS,
            true,
        ),
        Source("urlhaus.txt", "https://urlhaus.abuse.ch/downloads/hostfile/", Category.MALWARE, true),
    )

    private const val MAX_AGE_MS = 24L * 60 * 60 * 1000
    private const val MAX_BYTES = 30L * 1024 * 1024
    private val running = AtomicBoolean(false)

    fun start(ctx: Context, prefs: ShieldsPrefs) {
        if (!running.compareAndSet(false, true)) return
        val dir = File(ctx.filesDir, "filters").apply { mkdirs() }
        thread(name = "filter-lists", isDaemon = true) {
            try {
                loadCached(dir)
                var updated = false
                for (s in sources) {
                    val f = File(dir, s.file)
                    val stale = !f.exists() || System.currentTimeMillis() - f.lastModified() > MAX_AGE_MS
                    if (stale && download(s.url, f)) updated = true
                }
                if (updated) {
                    prefs.lastFilterUpdate = System.currentTimeMillis()
                    loadCached(dir)
                }
            } catch (_: Exception) {
            } finally {
                running.set(false)
            }
        }
    }

    private fun loadCached(dir: File) {
        val loaded = EnumMap<Category, HostSet>(Category::class.java)
        for (s in sources) {
            val f = File(dir, s.file)
            if (!f.exists()) continue
            val set = loaded.getOrPut(s.category) { HostSet() }
            try {
                f.bufferedReader().useLines { lines ->
                    for (line in lines) FilterParser.parseLine(line, s.hostsFormat)?.let { set.add(it) }
                }
            } catch (_: Exception) {
            }
        }
        if (loaded.isNotEmpty()) HostBlocker.install(loaded)
    }

    private fun download(url: String, dest: File): Boolean {
        val tmp = File(dest.path + ".tmp")
        val conn = URL(url).openConnection() as HttpURLConnection
        try {
            conn.connectTimeout = 15000
            conn.readTimeout = 30000
            conn.setRequestProperty("User-Agent", "GBrowser-Android")
            if (conn.responseCode != 200) return false
            var total = 0L
            var tooBig = false
            conn.inputStream.use { input ->
                tmp.outputStream().use { out ->
                    val buf = ByteArray(16384)
                    while (true) {
                        val n = input.read(buf)
                        if (n < 0) break
                        total += n
                        if (total > MAX_BYTES) {
                            tooBig = true
                            break
                        }
                        out.write(buf, 0, n)
                    }
                }
            }
            if (tooBig || total == 0L) return false
            dest.delete()
            return tmp.renameTo(dest)
        } catch (_: Exception) {
            return false
        } finally {
            conn.disconnect()
            tmp.delete()
        }
    }
}
