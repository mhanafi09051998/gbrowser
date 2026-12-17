package com.gbrowser.app.data

import android.content.Context
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
import java.util.concurrent.Executors

data class Entry(val title: String, val url: String, val time: Long)

class EntryStore(ctx: Context, name: String, private val max: Int) {
    private val file = File(ctx.filesDir, "$name.json")
    private val items = ArrayList<Entry>()

    init {
        load()
    }

    private fun load() {
        try {
            if (!file.exists()) return
            val arr = JSONArray(file.readText())
            for (i in 0 until arr.length()) {
                val o = arr.getJSONObject(i)
                items.add(Entry(o.optString("t"), o.getString("u"), o.optLong("ts")))
            }
        } catch (_: Exception) {
            items.clear()
        }
    }

    private fun persist() {
        val arr = JSONArray()
        for (e in items) arr.put(JSONObject().put("t", e.title).put("u", e.url).put("ts", e.time))
        val text = arr.toString()
        io.execute {
            try {
                file.writeText(text)
            } catch (_: Exception) {
            }
        }
    }

    @Synchronized
    fun all(): List<Entry> = ArrayList(items)

    @Synchronized
    fun contains(url: String): Boolean = items.any { it.url == url }

    @Synchronized
    fun add(e: Entry) {
        items.removeAll { it.url == e.url }
        items.add(e)
        while (items.size > max) items.removeAt(0)
        persist()
    }

    @Synchronized
    fun remove(url: String) {
        items.removeAll { it.url == url }
        persist()
    }

    @Synchronized
    fun clear() {
        items.clear()
        persist()
    }

    private companion object {
        val io = Executors.newSingleThreadExecutor()
    }
}
