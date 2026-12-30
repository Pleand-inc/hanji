#![cfg(test)]

use std::env;
use std::fs::{self, File};
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::thread;

use crate::room::Room;
use crate::stage::wait_until;

pub const HOST: &str = "localhost";
const PORT: u16 = 443;
const FOLDER_OF_THE_RELAY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../relay");
const CERTIFICATE_THAT_WINDOWS_TRUSTS: &str = "HANJI_CERTIFICATE_OF_THE_TEST";
const FILES_OF_THE_CERTIFICATE: [&str; 2] = ["key.pem", "certificate.pem"];
const CONFIGURATION: &str = "wrangler.jsonc";
const LINE: &str = "dev --local --config wrangler.jsonc --persist-to state --ip 127.0.0.1 --port 443 --inspector-port 0 --local-protocol https --https-key-path key.pem --https-cert-path certificate.pem --show-interactive-dev-session false";
const KEEPS_WRANGLER_OFF_THE_NETWORK: [(&str, &str); 4] = [
    ("CLOUDFLARE_CF_FETCH_ENABLED", "false"),
    ("WRANGLER_HIDE_BANNER", "true"),
    ("WRANGLER_SEND_ERROR_REPORTS", "false"),
    ("WRANGLER_SEND_METRICS", "false"),
];

pub struct RelayOfThisRepository {
    room: Room,
    program: Child,
}

fn configuration_that_lists(groups: &[&str]) -> String {
    let mut text = fs::read_to_string(Path::new(FOLDER_OF_THE_RELAY).join(CONFIGURATION)).unwrap();
    let worker = format!("{FOLDER_OF_THE_RELAY}/src/worker.ts");
    for (written, wanted) in [
        ("\"src/worker.ts\"", format!("{worker:?}")),
        (
            "\"LISTED_GROUPS\": []",
            format!("\"LISTED_GROUPS\": {groups:?}"),
        ),
    ] {
        assert!(text.contains(written), "the relay configures no {written}");
        text = text.replace(written, &wanted);
    }
    text
}

fn started_in(folder: &Path) -> Child {
    let wrangler = Path::new(FOLDER_OF_THE_RELAY).join("node_modules/wrangler/bin/wrangler.js");
    assert!(
        wrangler.is_file(),
        "install the packages of the relay with `pnpm install` before this test"
    );
    let log = File::create(folder.join("log")).unwrap();
    let program = Command::new("node")
        .arg(wrangler)
        .args(LINE.split(' '))
        .current_dir(folder)
        .envs(KEEPS_WRANGLER_OFF_THE_NETWORK)
        .stdout(log.try_clone().unwrap())
        .stderr(log)
        .spawn()
        .unwrap();
    wait_until("the relay", || {
        TcpStream::connect((Ipv4Addr::LOCALHOST, PORT)).is_ok()
    });
    program
}

impl RelayOfThisRepository {
    pub fn that_lists_nobody() -> Self {
        let certificate = env::var_os(CERTIFICATE_THAT_WINDOWS_TRUSTS)
            .map(PathBuf::from)
            .expect("name the folder of a certificate for localhost that Windows trusts");
        let room = Room::for_the_test("app-relay");
        for name in FILES_OF_THE_CERTIFICATE {
            fs::copy(certificate.join(name), room.at(name)).unwrap();
        }
        fs::write(room.at(CONFIGURATION), configuration_that_lists(&[])).unwrap();
        Self {
            program: started_in(room.path()),
            room,
        }
    }

    fn stop(&mut self) {
        Command::new("taskkill")
            .args(["/t", "/f", "/pid", &self.program.id().to_string()])
            .output()
            .unwrap();
        self.program.wait().unwrap();
    }

    pub fn starts_again_and_lists(&mut self, group: &str) {
        self.stop();
        let configuration = configuration_that_lists(&[group]);
        fs::write(self.room.at(CONFIGURATION), configuration).unwrap();
        self.program = started_in(self.room.path());
    }
}

impl Drop for RelayOfThisRepository {
    fn drop(&mut self) {
        self.stop();
        if thread::panicking() {
            let log = fs::read_to_string(self.room.at("log")).unwrap_or_default();
            eprintln!("{log}");
        }
    }
}
