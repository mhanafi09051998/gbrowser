package com.gbrowser.app.shields

object FallbackHosts {
    val byCategory: Map<Category, List<String>> = mapOf(
        Category.ADS to listOf(
            "doubleclick.net", "googlesyndication.com", "googleadservices.com", "adservice.google.com",
            "adnxs.com", "taboola.com", "outbrain.com", "criteo.com", "criteo.net", "pubmatic.com",
            "rubiconproject.com", "openx.net", "adsrvr.org", "moatads.com", "amazon-adsystem.com",
        ),
        Category.TRACKERS to listOf(
            "google-analytics.com", "scorecardresearch.com", "quantserve.com", "hotjar.com", "mixpanel.com",
            "segment.io", "fullstory.com", "mouseflow.com", "crazyegg.com", "branch.io", "appsflyer.com",
            "adjust.com", "app-measurement.com", "connect.facebook.net",
        ),
        Category.MALWARE to listOf(
            "malware-check.disconnect.me",
        ),
    )
}
