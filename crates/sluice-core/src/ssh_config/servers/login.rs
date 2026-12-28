//! Which key a server of the configuration is logged in to with.

use std::path::PathBuf;

use crate::{Login, ssh_config::LocalAccount, ssh_config::SshFiles, ssh_config::path::expand};

/// The keys `ssh` tries on its own that Sluice can read, the most usual today first.
const USUAL: [&str; 3] = ["id_ed25519", "id_ecdsa", "id_rsa"];

/// The first named key file that exists, else the first usual one, else the password.
pub(super) fn login(
    named: &[String],
    host: &str,
    account: &LocalAccount,
    files: &dyn SshFiles,
) -> Login {
    let turned_off = !named.is_empty() && named.iter().all(|one| one.eq_ignore_ascii_case("none"));
    if turned_off {
        return Login::Password;
    }
    let named = named.iter().filter_map(|one| key_path(one, host, account));
    let folder = account.home.join(".ssh");
    let usual = USUAL.iter().map(|name| folder.join(name));
    match named.chain(usual).find(|path| files.is_file(path)) {
        Some(path) => Login::KeyFile { path },
        None => Login::Password,
    }
}

/// `%h` is the server and `%d` the home folder. A name with another `%` is not understood.
fn key_path(text: &str, host: &str, account: &LocalAccount) -> Option<PathBuf> {
    let home = account.home.to_str()?;
    let mut filled = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            filled.push(c);
            continue;
        }
        match chars.next()? {
            'h' => filled.push_str(host),
            'd' => filled.push_str(home),
            '%' => filled.push('%'),
            _ => return None,
        }
    }
    // Relative to where `ssh` is usually started from.
    Some(expand(&filled, &account.home, &account.home))
}
