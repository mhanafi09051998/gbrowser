package com.gbrowser.app.ui

import android.app.Activity
import android.view.LayoutInflater
import android.view.View
import android.view.ViewGroup
import android.widget.ArrayAdapter
import android.widget.ImageButton
import android.widget.ListView
import android.widget.TextView
import com.gbrowser.app.R
import com.gbrowser.app.browser.Omnibox
import com.gbrowser.app.browser.Tab
import com.gbrowser.app.browser.TabManager
import com.gbrowser.app.data.Entry
import com.gbrowser.app.data.EntryStore
import com.google.android.material.dialog.MaterialAlertDialogBuilder

object Dialogs {
    fun showEntries(
        a: Activity,
        title: String,
        store: EntryStore,
        clearLabel: String?,
        onOpen: (String) -> Unit,
    ) {
        val items = store.all().reversed().toMutableList()
        if (items.isEmpty()) {
            MaterialAlertDialogBuilder(a).setTitle(title).setMessage("Nothing here yet.")
                .setPositiveButton("OK", null).show()
            return
        }
        val adapter = object : ArrayAdapter<Entry>(a, android.R.layout.simple_list_item_2, android.R.id.text1, items) {
            override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
                val v = super.getView(position, convertView, parent)
                val e = getItem(position)
                val t1 = v.findViewById<TextView>(android.R.id.text1)
                val t2 = v.findViewById<TextView>(android.R.id.text2)
                t1.text = if (e == null) "" else e.title.ifBlank { e.url }
                t2.text = e?.url ?: ""
                t1.maxLines = 1
                t2.maxLines = 1
                t1.ellipsize = android.text.TextUtils.TruncateAt.END
                t2.ellipsize = android.text.TextUtils.TruncateAt.END
                return v
            }
        }
        val list = ListView(a)
        list.adapter = adapter
        val builder = MaterialAlertDialogBuilder(a).setTitle("$title (long-press to remove)")
            .setView(list).setNegativeButton("Close", null)
        if (clearLabel != null) {
            builder.setNeutralButton(clearLabel) { _, _ -> store.clear() }
        }
        val dialog = builder.show()
        list.setOnItemClickListener { _, _, pos, _ ->
            adapter.getItem(pos)?.let { onOpen(it.url) }
            dialog.dismiss()
        }
        list.setOnItemLongClickListener { _, _, pos, _ ->
            adapter.getItem(pos)?.let {
                store.remove(it.url)
                adapter.remove(it)
            }
            true
        }
    }

    fun showTabs(a: Activity, manager: TabManager) {
        val list = ListView(a)
        val adapter = object : ArrayAdapter<Tab>(a, R.layout.item_tab, manager.tabs) {
            override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
                val v = convertView ?: LayoutInflater.from(a).inflate(R.layout.item_tab, parent, false)
                val tab = getItem(position) ?: return v
                v.findViewById<TextView>(R.id.tabTitle).text = tab.title.ifBlank { "New tab" }
                v.findViewById<TextView>(R.id.tabUrl).text = Omnibox.display(tab.url.ifEmpty { tab.pendingUrl.orEmpty() })
                v.findViewById<ImageButton>(R.id.tabClose).setOnClickListener {
                    manager.close(tab)
                    notifyDataSetChanged()
                }
                return v
            }
        }
        list.adapter = adapter
        val dialog = MaterialAlertDialogBuilder(a).setTitle("Tabs").setView(list)
            .setPositiveButton("New tab") { _, _ -> manager.newTab() }
            .setNegativeButton("Close", null).show()
        list.setOnItemClickListener { _, _, pos, _ ->
            adapter.getItem(pos)?.let { manager.select(it) }
            dialog.dismiss()
        }
    }

    fun showAbout(a: Activity, version: String, onCheckUpdates: () -> Unit) {
        MaterialAlertDialogBuilder(a).setTitle("GBrowser $version")
            .setMessage(
                "A lightweight private browser with built-in Shields: ad, tracker and malware blocking, " +
                    "HTTPS upgrades, third-party cookie blocking and anti-fingerprinting.\n\n" +
                    "Default search: Google.",
            )
            .setPositiveButton("Check for updates") { _, _ -> onCheckUpdates() }
            .setNegativeButton("Close", null).show()
    }

    fun confirmClearData(a: Activity, onConfirm: () -> Unit) {
        MaterialAlertDialogBuilder(a).setTitle("Delete browsing data")
            .setMessage("This clears history, cache, cookies and site data.")
            .setPositiveButton("Delete") { _, _ -> onConfirm() }
            .setNegativeButton("Cancel", null).show()
    }
}
