//! The JavaScript a browser needs to load wasm.
//!
//! Browsers cannot start a wasm module from HTML alone, so wasm-bindgen
//! generates a module of glue. No JavaScript is written by hand beyond the one
//! line here, which makes that module start itself: the page can then link it
//! as an external script, which `script-src 'self'` allows, where Leptos's
//! `<HydrationScripts>` would add an inline one.

/// The glue in `js`, starting itself with the wasm file `wasm` beside it.
///
/// It imports its own URL, which yields this same module, because the minifier
/// renames everything in it but the exports. It waits for the page to load so
/// that the wasm does not compete with the portrait for a slow connection.
pub fn self_starting(js: &str, wasm: &str) -> String {
    format!(
        "{js}\nimport(import.meta.url).then(async m=>{{\
         document.readyState===\"complete\"||\
         await new Promise(r=>addEventListener(\"load\",r,{{once:true}}));\
         await m.default({{module_or_path:new URL(\"{wasm}\",import.meta.url)}});\
         m.hydrate()}});\n"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glue_loads_the_wasm_beside_it_then_hydrates() {
        let js = self_starting("export{a as default};", "site-1f.wasm");
        assert!(js.starts_with("export{a as default};\n"));
        assert!(
            js.contains(r#"m.default({module_or_path:new URL("site-1f.wasm",import.meta.url)})"#)
        );
        assert!(js.ends_with("m.hydrate()});\n"));
    }
}
