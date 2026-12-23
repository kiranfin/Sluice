//! Puts the app icon into the program, where Windows looks for it.

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=sluice.rc");
    println!("cargo:rerun-if-changed=assets/app-icon/sluice.ico");
    embed_resource::compile("sluice.rc", embed_resource::NONE).manifest_optional()?;
    Ok(())
}
