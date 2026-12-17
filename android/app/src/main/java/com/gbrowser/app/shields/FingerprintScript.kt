package com.gbrowser.app.shields

import android.content.Context
import org.json.JSONArray

object FingerprintScript {
    @Volatile
    private var body: String? = null

    fun build(ctx: Context, prefs: ShieldsPrefs): String {
        val js = body ?: ctx.assets.open("fingerprint.js").bufferedReader().use { it.readText() }.also { body = it }
        val off = JSONArray(prefs.offSites().toList()).toString()
        return "(function(){var off=" + off + ";if(off.indexOf(location.hostname)>=0)return;" + js + "\n})();"
    }
}
