//! Gives the program its icon and the details that Windows shows about it.

use std::{env, io};

const ICON: &str = "icons/app.ico";
const NAME: &str = "Last Media Server";

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed={ICON}");
    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return Ok(());
    }
    winresource::WindowsResource::new()
        .set_icon(ICON)
        .set("ProductName", NAME)
        .set("FileDescription", NAME)
        .compile()
}
