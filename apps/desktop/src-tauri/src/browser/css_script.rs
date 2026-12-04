/// A script that adds `css` to the loaded page as its last style sheet.
pub fn css_script(css: &str) -> String {
    let literal = serde_json::to_string(css).unwrap_or_else(|_| "\"\"".into());
    format!(
        "(function(){{const style=document.createElement('style');\
         style.textContent={literal};\
         (document.head||document.documentElement).appendChild(style);}})();"
    )
}
