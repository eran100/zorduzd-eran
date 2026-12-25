use std::io::{Error, Result};

/// Embeds the icon. The BepInEx plugin is a separate project, see scripts/release.sh.
fn main() -> Result<()> {
    println!("cargo:rerun-if-env-changed=BUILD_ON_CI");
    if std::env::var("BUILD_ON_CI").is_ok()
        || std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
    {
        return Ok(());
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/zorduzd.ico");
    res.compile().map_err(Error::other)
}
