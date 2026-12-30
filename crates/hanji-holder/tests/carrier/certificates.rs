#![cfg(test)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use rustls::crypto::aws_lc_rs::default_provider;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};
use rustls::{ClientConfig, ServerConfig};
use rustls_platform_verifier::verifier_for_dbg;

pub struct Certificates {
    pub server: ServerConfig,
    pub trust: ClientConfig,
}

const OPENSSL: &str = if cfg!(windows) {
    "openssl"
} else {
    "/usr/bin/openssl"
};

fn openssl(folder: &Path, line: &str) {
    let output = Command::new(OPENSSL)
        .args(line.split(' '))
        .current_dir(folder)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
}

fn files_for(name: &str, folder: &Path) {
    fs::write(
        folder.join("extensions"),
        format!(
            "subjectAltName=DNS:{name}\nextendedKeyUsage=serverAuth\nbasicConstraints=CA:FALSE\n"
        ),
    )
    .unwrap();
    openssl(
        folder,
        "req -x509 -newkey rsa:2048 -nodes -sha256 -days 30 -subj /CN=hanji-test-authority -keyout authority.key -out authority.pem",
    );
    openssl(
        folder,
        &format!(
            "req -newkey rsa:2048 -nodes -sha256 -subj /CN={name} -keyout server.key -out server.csr"
        ),
    );
    openssl(
        folder,
        "x509 -req -sha256 -in server.csr -CA authority.pem -CAkey authority.key -set_serial 7 -days 30 -extfile extensions -out server.pem",
    );
}

fn new_folder() -> PathBuf {
    let number = getrandom::u64().unwrap();
    let folder = std::env::temp_dir().join(format!("hanji-carrier-{number:016x}"));
    fs::create_dir(&folder).unwrap();
    folder
}

pub fn certificates_for(name: &str) -> Certificates {
    let folder = new_folder();
    files_for(name, &folder);
    let authority = CertificateDer::from_pem_file(folder.join("authority.pem")).unwrap();
    let chain = vec![CertificateDer::from_pem_file(folder.join("server.pem")).unwrap()];
    let key = PrivateKeyDer::from_pem_file(folder.join("server.key")).unwrap();
    fs::remove_dir_all(&folder).unwrap();
    let server = ServerConfig::builder_with_provider(default_provider().into())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(chain, key)
        .unwrap();
    let trust = ClientConfig::builder_with_provider(default_provider().into())
        .with_safe_default_protocol_versions()
        .unwrap()
        .dangerous()
        .with_custom_certificate_verifier(verifier_for_dbg(authority, default_provider().into()))
        .with_no_client_auth();
    Certificates { server, trust }
}
