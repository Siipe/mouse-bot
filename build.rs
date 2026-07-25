fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        if let Err(e) = try_embed_winres() {
            println!("cargo:warning=winres not available ({}), skipping", e);
        }
    }
}

#[cfg(windows)]
fn try_embed_winres() -> Result<(), String> {
    let mut res = winresource::WindowsResource::new();
    res.set("ProductName", "Siipe's 99 AFK Engine");
    res.set("FileDescription", "AFK cursor movement & activity monitor");
    res.set("LegalCopyright", "Siipe");
    res.set("OriginalFilename", "siipe-99-afk-engine.exe");
    res.compile().map_err(|e| format!("{:?}", e))
}

#[cfg(not(windows))]
fn try_embed_winres() -> Result<(), String> {
    Ok(())
}
