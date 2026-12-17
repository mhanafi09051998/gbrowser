package com.gbrowser.app.browser

import com.gbrowser.app.shields.Category

interface BrowserHost {
    fun onTabChanged(tab: Tab)
    fun onTabsChanged()
    fun onProgress(tab: Tab, percent: Int)
    fun onPageDone(tab: Tab)
    fun onBlocked(tab: Tab, category: Category)
    fun askHttpFallback(tab: Tab, originalUrl: String)
    fun onDownload(url: String, userAgent: String?, contentDisposition: String?, mime: String?)
}
