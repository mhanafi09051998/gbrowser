package com.gbrowser.app.shields

data class ParsedHost(val host: String, val thirdPartyOnly: Boolean)

object FilterParser {
    private val allowedOptions = setOf(
        "third-party", "3p", "script", "image", "stylesheet", "xmlhttprequest", "subdocument",
        "popup", "ping", "media", "font", "object", "other", "important",
    )
    private val whitespace = Regex("\\s+")

    fun parseLine(line: String, hostsFormat: Boolean): ParsedHost? {
        val l = line.trim()
        if (l.isEmpty() || l[0] == '#' || l[0] == '!' || l[0] == '[') return null
        return if (hostsFormat) parseHostsLine(l) else parseAdblockLine(l)
    }

    private fun parseHostsLine(l: String): ParsedHost? {
        val parts = l.split(whitespace)
        val host = when {
            parts.size >= 2 && (parts[0] == "0.0.0.0" || parts[0] == "127.0.0.1") -> parts[1]
            parts.size == 1 -> parts[0]
            else -> return null
        }
        return if (validHost(host)) ParsedHost(host.lowercase(), false) else null
    }

    private fun parseAdblockLine(l: String): ParsedHost? {
        if (!l.startsWith("||")) return null
        var end = l.length
        for (i in 2 until l.length) {
            val c = l[i]
            if (c == '^' || c == '/' || c == '$' || c == ':' || c == '*' || c == '|') {
                end = i
                break
            }
        }
        val host = l.substring(2, end)
        if (!validHost(host)) return null
        var rest = l.substring(end)
        if (rest.startsWith("^")) rest = rest.substring(1)
        if (rest == "|") rest = ""
        if (rest.isEmpty()) return ParsedHost(host.lowercase(), false)
        if (!rest.startsWith("$")) return null
        val options = rest.substring(1).split(',')
        if (options.any { it !in allowedOptions }) return null
        val thirdParty = options.any { it == "third-party" || it == "3p" }
        return ParsedHost(host.lowercase(), thirdParty)
    }

    private fun validHost(h: String): Boolean {
        if (h.length < 4 || h.length > 253 || !h.contains('.') || h.startsWith('.') || h.endsWith('.')) return false
        if (h.all { it.isDigit() || it == '.' }) return false
        return h.all { it.isLetterOrDigit() || it == '.' || it == '-' }
    }
}
