//! With the keyring switched off, say so where it changes what the user sees.

mod common;

#[test]
fn status_names_the_switch() {
    let out = common::bloomctl()
        .args(["auth", "status"])
        .env_remove("BLOOMCTL_API_TOKEN")
        .env("BLOOMCTL_CONFIG", "/nonexistent/bloomctl.toml")
        .output()
        .expect("run");
    let shown = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(shown.contains("BLOOMCTL_KEYRING=off"), "{shown}");
}
