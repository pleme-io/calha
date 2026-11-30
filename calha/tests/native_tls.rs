use std::path::Path;

#[test]
fn the_lock_resolves_no_native_openssl() {
    let lock = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../Cargo.lock"))
        .expect("workspace Cargo.lock");
    let native: Vec<&str> = ["openssl-sys", "native-tls"]
        .into_iter()
        .filter(|name| lock.contains(&format!("name = \"{name}\"")))
        .collect();
    assert!(
        native.is_empty(),
        "Cargo.lock resolves {native:?}; TLS must stay on rustls"
    );
}
