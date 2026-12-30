#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use rustls::ServerConfig;
use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

const OPENSSL: &str = if cfg!(windows) {
    "openssl"
} else {
    "/usr/bin/openssl"
};
const EXTENSIONS: &str =
    "subjectAltName=DNS:localhost\nextendedKeyUsage=serverAuth\nbasicConstraints=CA:FALSE\n";
const COMMANDS: [&str; 3] = [
    "req -x509 -newkey rsa:2048 -nodes -sha256 -days 30 -subj /CN=hanji-test-authority -keyout authority.key -out authority.pem",
    "req -newkey rsa:2048 -nodes -sha256 -subj /CN=localhost -keyout server.key -out server.csr",
    "x509 -req -sha256 -in server.csr -CA authority.pem -CAkey authority.key -set_serial 7 -days 30 -extfile extensions -out server.pem",
];

#[derive(Clone)]
pub struct Certificates {
    pub server: ServerConfig,
    pub authority: PathBuf,
}

pub fn certificates_in(folder: &Path) -> Certificates {
    fs::create_dir(folder).unwrap();
    fs::write(folder.join("extensions"), EXTENSIONS).unwrap();
    for line in COMMANDS {
        let output = Command::new(OPENSSL)
            .args(line.split(' '))
            .current_dir(folder)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
    }
    let chain = vec![CertificateDer::from_pem_file(folder.join("server.pem")).unwrap()];
    let key = PrivateKeyDer::from_pem_file(folder.join("server.key")).unwrap();
    let server = ServerConfig::builder_with_provider(default_provider().into())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .unwrap();
    Certificates {
        server,
        authority: folder.join("authority.pem"),
    }
}
