pub fn sidebar_html() -> &'static str {
    concat!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="dark">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>GBrowser Side Panel</title>
<style>
"##,
        include_str!("../../assets/web/sidebar.css"),
        r##"</style>
</head>
<body>
"##,
        include_str!("../../assets/web/sidebar_body.html"),
        "\n<script>\n",
        include_str!("../../assets/web/sidebar.js"),
        "</script>\n</body>\n</html>"
    )
}
