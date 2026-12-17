package com.gbrowser.app.shields

import android.content.Context
import java.util.concurrent.atomic.AtomicLong

class ShieldsPrefs(ctx: Context) {
    private val p = ctx.getSharedPreferences("shields", Context.MODE_PRIVATE)
    private val pending = AtomicLong(0)

    var enabled: Boolean
        get() = p.getBoolean("enabled", true)
        set(v) = p.edit().putBoolean("enabled", v).apply()

    var httpsOnly: Boolean
        get() = p.getBoolean("https_only", true)
        set(v) = p.edit().putBoolean("https_only", v).apply()

    var fingerprint: Boolean
        get() = p.getBoolean("fingerprint", true)
        set(v) = p.edit().putBoolean("fingerprint", v).apply()

    var lastFilterUpdate: Long
        get() = p.getLong("last_filter_update", 0L)
        set(v) = p.edit().putLong("last_filter_update", v).apply()

    var lastUpdateCheck: Long
        get() = p.getLong("last_update_check", 0L)
        set(v) = p.edit().putLong("last_update_check", v).apply()

    fun offSites(): Set<String> = HashSet(p.getStringSet("off_sites", emptySet()) ?: emptySet())

    fun isSiteOff(host: String?): Boolean = host != null && offSites().contains(host.lowercase())

    fun setSiteOff(host: String, off: Boolean) {
        val s = offSites().toMutableSet()
        if (off) s.add(host.lowercase()) else s.remove(host.lowercase())
        p.edit().putStringSet("off_sites", s).apply()
    }

    fun addBlocked() {
        pending.incrementAndGet()
    }

    fun totalBlocked(): Long = p.getLong("total_blocked", 0L) + pending.get()

    fun flush() {
        val n = pending.getAndSet(0)
        if (n > 0) p.edit().putLong("total_blocked", p.getLong("total_blocked", 0L) + n).apply()
    }
}
