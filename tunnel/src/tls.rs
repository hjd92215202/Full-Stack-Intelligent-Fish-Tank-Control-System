use rustls::{ServerConfig, ClientConfig, RootCertStore};
use std::sync::Arc;
use std::fs;
use anyhow::Result;
use tracing::info;

pub fn load_server_config(cert_path: &str, key_path: &str) -> Result<Arc<ServerConfig>> {
    let cert_file = fs::read(cert_path)?;
    let key_file = fs::read(key_path)?;

    let certs = rustls_pemfile::certs(&mut &cert_file[..])
        .collect::<Result<Vec<_>, _>>()?;
    let mut keys = rustls_pemfile::pkcs8_private_keys(&mut &key_file[..])
        .collect::<Result<Vec<_>, _>>()?;

    if keys.is_empty() {
        anyhow::bail!("No private keys found in key file");
    }

    let config = ServerConfig::builder()
        .with_single_cert(certs, keys.remove(0).into())?;

    info!("Server TLS config loaded from {} and {}", cert_path, key_path);
    Ok(Arc::new(config))
}

pub fn load_client_config(ca_path: &str, cert_path: &str, key_path: &str) -> Result<Arc<ClientConfig>> {
    let ca_file = fs::read(ca_path)?;
    let cert_file = fs::read(cert_path)?;
    let key_file = fs::read(key_path)?;

    let mut root_store = RootCertStore::empty();
    let ca_certs = rustls_pemfile::certs(&mut &ca_file[..])
        .collect::<Result<Vec<_>, _>>()?;
    for cert in ca_certs {
        root_store.add(cert)?;
    }

    let certs = rustls_pemfile::certs(&mut &cert_file[..])
        .collect::<Result<Vec<_>, _>>()?;
    let mut keys = rustls_pemfile::pkcs8_private_keys(&mut &key_file[..])
        .collect::<Result<Vec<_>, _>>()?;

    if keys.is_empty() {
        anyhow::bail!("No private keys found in key file");
    }

    let config = ClientConfig::builder()
        .with_root_certificates(root_store)
        .with_client_auth_cert(certs, keys.remove(0).into())?;

    info!("Client TLS config loaded from {}, {}, and {}", ca_path, cert_path, key_path);
    Ok(Arc::new(config))
}
