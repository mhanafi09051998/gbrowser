pub fn newtab_html(light_theme: bool) -> String {
    let theme_attr = if light_theme { "light" } else { "dark" };
    let template = concat!(
        r##"<!DOCTYPE html>
<html lang="en" data-theme="__THEME__">
<head>
<meta charset="utf-8" />
<meta name="viewport" content="width=device-width, initial-scale=1" />
<title>New Tab - GBrowser</title>
<style>
"##,
        include_str!("../../assets/web/newtab.css"),
        r##"</style>
</head>
<body>
"##,
        include_str!("../../assets/web/newtab_body.html"),
        "\n<script>\n",
        include_str!("../../assets/web/newtab.js"),
        "</script>\n</body>\n</html>"
    );
    template.replace("__THEME__", theme_attr)
}
