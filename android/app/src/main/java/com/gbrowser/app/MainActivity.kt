package com.gbrowser.app

import android.app.DownloadManager
import android.content.Intent
import android.content.res.Configuration
import android.graphics.drawable.Drawable
import android.os.Bundle
import android.view.KeyEvent
import android.view.View
import android.view.inputmethod.EditorInfo
import android.view.inputmethod.InputMethodManager
import android.widget.EditText
import android.widget.ImageButton
import android.widget.ProgressBar
import android.widget.TextView
import android.widget.Toast
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.ContextCompat
import androidx.core.net.toUri
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.widget.doAfterTextChanged
import com.gbrowser.app.browser.BrowserHost
import com.gbrowser.app.browser.DownloadHelper
import com.gbrowser.app.browser.Omnibox
import com.gbrowser.app.browser.Tab
import com.gbrowser.app.browser.TabManager
import com.gbrowser.app.data.Entry
import com.gbrowser.app.data.EntryStore
import com.gbrowser.app.shields.Category
import com.gbrowser.app.shields.FilterLists
import com.gbrowser.app.shields.ShieldsPrefs
import com.gbrowser.app.ui.Dialogs
import com.gbrowser.app.ui.MenuActions
import com.gbrowser.app.ui.MenuSheet
import com.gbrowser.app.ui.PageTools
import com.gbrowser.app.ui.ShieldsDialog
import com.google.android.material.dialog.MaterialAlertDialogBuilder

class MainActivity : AppCompatActivity(), BrowserHost {
    private lateinit var shields: ShieldsPrefs
    private lateinit var tabs: TabManager
    private lateinit var bookmarks: EntryStore
    private lateinit var history: EntryStore
    private lateinit var urlInput: EditText
    private lateinit var progress: ProgressBar
    private lateinit var tabCount: TextView
    private lateinit var btnReload: ImageButton
    private lateinit var btnBack: ImageButton
    private lateinit var btnForward: ImageButton
    private lateinit var findBar: View
    private lateinit var findInput: EditText
    private var reloadIcon: Drawable? = null
    private var stopIcon: Drawable? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        WindowCompat.setDecorFitsSystemWindows(window, false)
        setContentView(R.layout.activity_main)
        val root = findViewById<View>(R.id.root)
        ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
            val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.ime())
            v.setPadding(b.left, b.top, b.right, b.bottom)
            insets
        }
        val night = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) ==
            Configuration.UI_MODE_NIGHT_YES
        val controller = WindowCompat.getInsetsController(window, root)
        controller.isAppearanceLightStatusBars = !night
        controller.isAppearanceLightNavigationBars = !night

        shields = ShieldsPrefs(this)
        bookmarks = EntryStore(this, "bookmarks", 2000)
        history = EntryStore(this, "history", 1500)
        FilterLists.start(this, shields)
        bindViews()
        tabs = TabManager(this, shields, this, findViewById(R.id.webContainer))
        tabs.restore(getSharedPreferences("session", MODE_PRIVATE))
        if (tabs.tabs.isEmpty()) tabs.newTab()
        handleIntent(intent)
        wireBack()
        PageTools.autoCheckUpdates(this, shields)
    }

    private fun bindViews() {
        urlInput = findViewById(R.id.urlInput)
        progress = findViewById(R.id.progress)
        tabCount = findViewById(R.id.tabCount)
        btnReload = findViewById(R.id.btnReload)
        btnBack = findViewById(R.id.btnBack)
        btnForward = findViewById(R.id.btnForward)
        findBar = findViewById(R.id.findBar)
        findInput = findViewById(R.id.findInput)
        reloadIcon = ContextCompat.getDrawable(this, R.drawable.ic_reload)
        stopIcon = ContextCompat.getDrawable(this, R.drawable.ic_close)

        urlInput.setOnEditorActionListener { v, action, event ->
            val enter = event != null && event.keyCode == KeyEvent.KEYCODE_ENTER && event.action == KeyEvent.ACTION_DOWN
            if (action == EditorInfo.IME_ACTION_GO || enter) {
                tabs.current?.webView?.loadUrl(Omnibox.resolve(v.text.toString()))
                v.clearFocus()
                hideKeyboard()
                true
            } else {
                false
            }
        }
        btnBack.setOnClickListener { tabs.current?.webView?.goBack() }
        btnForward.setOnClickListener { tabs.current?.webView?.goForward() }
        findViewById<View>(R.id.btnHome).setOnClickListener { tabs.current?.webView?.loadUrl(Omnibox.NEW_TAB) }
        findViewById<View>(R.id.btnTabs).setOnClickListener { Dialogs.showTabs(this, tabs) }
        findViewById<View>(R.id.btnMenu).setOnClickListener { MenuSheet(this, menuActions()).show() }
        findViewById<View>(R.id.btnShield).setOnClickListener { showShields() }
        btnReload.setOnClickListener {
            val t = tabs.current ?: return@setOnClickListener
            if (t.progress < 100) t.webView.stopLoading() else t.webView.reload()
        }
        findInput.doAfterTextChanged { tabs.current?.webView?.findAllAsync(it?.toString().orEmpty()) }
        findViewById<View>(R.id.findNext).setOnClickListener { tabs.current?.webView?.findNext(true) }
        findViewById<View>(R.id.findPrev).setOnClickListener { tabs.current?.webView?.findNext(false) }
        findViewById<View>(R.id.findClose).setOnClickListener { closeFind() }
    }

    private fun wireBack() {
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                val t = tabs.current
                when {
                    findBar.visibility == View.VISIBLE -> closeFind()
                    t != null && t.webView.canGoBack() -> t.webView.goBack()
                    t != null && tabs.tabs.size > 1 -> tabs.close(t)
                    else -> finish()
                }
            }
        })
    }

    private fun menuActions() = MenuActions(
        newTab = { tabs.newTab() },
        showTabs = { Dialogs.showTabs(this, tabs) },
        showBookmarks = { Dialogs.showEntries(this, "Bookmarks", bookmarks, null) { openUrl(it) } },
        showHistory = { Dialogs.showEntries(this, "History", history, "Clear all") { openUrl(it) } },
        openDownloads = {
            try {
                startActivity(Intent(DownloadManager.ACTION_VIEW_DOWNLOADS))
            } catch (_: Exception) {
                Toast.makeText(this, "No downloads app found", Toast.LENGTH_SHORT).show()
            }
        },
        toggleBookmark = { toggleBookmark() },
        isBookmarked = { tabs.current?.let { bookmarks.contains(it.url) } ?: false },
        find = { openFind() },
        zoom = { delta -> changeZoom(delta) },
        currentZoom = { tabs.current?.webView?.settings?.textZoom ?: 100 },
        clearData = { Dialogs.confirmClearData(this) { PageTools.clearBrowsingData(this, tabs, history) } },
        shields = { showShields() },
        print = { tabs.current?.let { PageTools.print(this, it) } },
        checkUpdates = { PageTools.checkUpdates(this, shields, true) },
        about = { Dialogs.showAbout(this, BuildConfig.VERSION_NAME) { PageTools.checkUpdates(this, shields, true) } },
        exit = { finishAndRemoveTask() },
    )

    private fun openUrl(url: String) {
        tabs.current?.webView?.loadUrl(url)
    }

    private fun showShields() {
        tabs.current?.let { ShieldsDialog.show(this, shields, tabs, it) }
    }

    private fun toggleBookmark() {
        val t = tabs.current ?: return
        if (t.url.isEmpty() || t.url == Omnibox.NEW_TAB) return
        if (bookmarks.contains(t.url)) {
            bookmarks.remove(t.url)
            Toast.makeText(this, "Bookmark removed", Toast.LENGTH_SHORT).show()
        } else {
            bookmarks.add(Entry(t.title.ifBlank { t.url }, t.url, System.currentTimeMillis()))
            Toast.makeText(this, "Bookmark added", Toast.LENGTH_SHORT).show()
        }
    }

    private fun changeZoom(delta: Int): Int {
        val s = tabs.current?.webView?.settings ?: return 100
        s.textZoom = (s.textZoom + delta).coerceIn(50, 200)
        return s.textZoom
    }

    private fun openFind() {
        findBar.visibility = View.VISIBLE
        findInput.requestFocus()
        (getSystemService(INPUT_METHOD_SERVICE) as InputMethodManager).showSoftInput(findInput, 0)
    }

    private fun closeFind() {
        findBar.visibility = View.GONE
        findInput.setText("")
        tabs.current?.webView?.clearMatches()
        hideKeyboard()
    }

    private fun hideKeyboard() {
        (getSystemService(INPUT_METHOD_SERVICE) as InputMethodManager)
            .hideSoftInputFromWindow(urlInput.windowToken, 0)
    }

    private fun handleIntent(i: Intent?) {
        if (i == null) return
        val data = i.data ?: return
        if (i.action == Intent.ACTION_VIEW && (data.scheme == "http" || data.scheme == "https")) {
            tabs.newTab(data.toString())
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        handleIntent(intent)
    }

    private fun updateNav() {
        val t = tabs.current ?: return
        btnBack.alpha = if (t.webView.canGoBack()) 1f else 0.4f
        btnForward.alpha = if (t.webView.canGoForward()) 1f else 0.4f
    }

    override fun onTabChanged(tab: Tab) {
        if (tab !== tabs.current) return
        if (!urlInput.hasFocus()) urlInput.setText(Omnibox.display(tab.url))
        updateNav()
    }

    override fun onTabsChanged() {
        tabCount.text = tabs.tabs.size.toString()
    }

    override fun onProgress(tab: Tab, percent: Int) {
        if (tab !== tabs.current) return
        progress.progress = percent
        progress.visibility = if (percent < 100) View.VISIBLE else View.GONE
        btnReload.setImageDrawable(if (percent < 100) stopIcon else reloadIcon)
    }

    override fun onPageDone(tab: Tab) {
        val url = tab.url
        if (url.startsWith("http://") || url.startsWith("https://")) {
            history.add(Entry(tab.title.ifBlank { url }, url, System.currentTimeMillis()))
        }
    }

    override fun onBlocked(tab: Tab, category: Category) = Unit

    override fun askHttpFallback(tab: Tab, originalUrl: String) {
        MaterialAlertDialogBuilder(this).setTitle("Connection not secure")
            .setMessage("This site does not support HTTPS. Open it over HTTP anyway?")
            .setPositiveButton("Open over HTTP") { _, _ ->
                originalUrl.toUri().host?.let { tab.httpAllowed.add(it) }
                tab.webView.loadUrl(originalUrl)
            }
            .setNegativeButton("Cancel", null).show()
    }

    override fun onDownload(url: String, userAgent: String?, contentDisposition: String?, mime: String?) {
        DownloadHelper.enqueue(this, url, userAgent, contentDisposition, mime)
    }

    override fun onPause() {
        super.onPause()
        tabs.save(getSharedPreferences("session", MODE_PRIVATE))
        shields.flush()
    }

    override fun onDestroy() {
        tabs.destroyAll()
        super.onDestroy()
    }
}
