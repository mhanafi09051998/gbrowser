pub fn chrome_html() -> &'static str {
    concat!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>GBrowser</title>
<style>
"##,
        include_str!("../../assets/web/chrome.css"),
        include_str!("../../assets/web/chrome_toolbar.css"),
        include_str!("../../assets/web/update.css"),
        r##"</style>
</head>
<body>
"##,
        include_str!("../../assets/web/chrome_body.html"),
        "\n<script>\n",
        include_str!("../../assets/web/chrome.js"),
        include_str!("../../assets/web/update.js"),
        "</script>\n</body>\n</html>"
    )
}
