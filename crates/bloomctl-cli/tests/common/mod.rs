// Each test file compiles this module on its own and uses one of the two.
#![allow(dead_code)]

use assert_cmd::cargo::CommandCargoExt;

/// The only ways a test starts the program: with the keyring switched off, so a
/// test never reads the developer's own.
pub fn bloomctl_std() -> std::process::Command {
    let mut c = std::process::Command::cargo_bin("bloomctl").expect("bloomctl binary");
    c.env("BLOOMCTL_KEYRING", "off");
    c
}

pub fn bloomctl() -> assert_cmd::Command {
    assert_cmd::Command::from_std(bloomctl_std())
}
