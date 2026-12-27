#![cfg(test)]

use std::path::Path;
use std::process::Command;

pub fn give_the_home(command: &mut Command, home: &Path) {
    command
        .env("HOME", home)
        .env("USERPROFILE", home)
        .env_remove("APPDATA")
        .env_remove("LOCALAPPDATA");
}
