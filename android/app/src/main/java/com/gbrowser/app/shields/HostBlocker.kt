package com.gbrowser.app.shields

class HostSet {
    val all = HashSet<String>()
    val thirdPartyOnly = HashSet<String>()

    fun add(p: ParsedHost) {
        if (p.thirdPartyOnly) thirdPartyOnly.add(p.host) else all.add(p.host)
    }
}

object HostBlocker {
    @Volatile
    private var sets: Map<Category, HostSet> = withFallback(emptyMap())

    fun install(loaded: Map<Category, HostSet>) {
        sets = withFallback(loaded)
    }

    fun size(): Int = sets.values.sumOf { it.all.size + it.thirdPartyOnly.size }

    fun match(requestHost: String, pageHost: String?, mainFrame: Boolean): Category? {
        val host = requestHost.lowercase()
        val snapshot = sets
        for (cat in Category.values()) {
            if (mainFrame && cat != Category.MALWARE) continue
            val set = snapshot[cat] ?: continue
            if (containsSuffix(set.all, host)) return cat
            if (!mainFrame && containsSuffix(set.thirdPartyOnly, host) && !sameSite(host, pageHost)) return cat
        }
        return null
    }

    private fun containsSuffix(set: Set<String>, host: String): Boolean {
        var h = host
        while (true) {
            if (set.contains(h)) return true
            val i = h.indexOf('.')
            if (i < 0) return false
            h = h.substring(i + 1)
        }
    }

    private fun sameSite(a: String, pageHost: String?): Boolean {
        if (pageHost == null) return false
        return registrable(a) == registrable(pageHost.lowercase())
    }

    private fun registrable(host: String): String {
        val labels = host.split('.')
        if (labels.size <= 2) return host
        val keep = if (labels.last().length == 2 && labels[labels.size - 2].length <= 3) 3 else 2
        return labels.takeLast(keep).joinToString(".")
    }

    private fun withFallback(loaded: Map<Category, HostSet>): Map<Category, HostSet> {
        val out = HashMap<Category, HostSet>()
        for ((cat, set) in loaded) out[cat] = set
        for ((cat, hosts) in FallbackHosts.byCategory) {
            val set = out.getOrPut(cat) { HostSet() }
            hosts.forEach { set.all.add(it) }
        }
        return out
    }
}
