#![cfg_attr(not(windows), allow(unused))]

#[cfg(windows)]
fn main() {
    // The service host is intentionally fail-closed until the authenticated
    // named-pipe protocol and service ACL installer land in milestone 3.
    eprintln!("NOVA SHIELD service host is not installable in this milestone.");
}

#[cfg(not(windows))]
fn main() {
    eprintln!("NOVA SHIELD is a Windows-only product.");
}
