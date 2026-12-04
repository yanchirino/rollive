use std::fs;
use std::io;
use std::path::Path;
use std::sync::Arc;

use rcgen::{CertifiedKey, generate_simple_self_signed};
use rustls::ServerConfig;
use rustls::crypto::aws_lc_rs;
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, PrivateKeyDer};

const CERT_FILE: &str = "cert.pem";
const KEY_FILE: &str = "key.pem";

/// A self-signed certificate kept in `dir`, so browsers that trusted it once keep trusting it.
/// Created for `hosts` the first time.
pub fn tls_identity(dir: &Path, hosts: &[String]) -> io::Result<Arc<ServerConfig>> {
    let (cert_path, key_path) = (dir.join(CERT_FILE), dir.join(KEY_FILE));
    if !cert_path.is_file() || !key_path.is_file() {
        let CertifiedKey { cert, signing_key } =
            generate_simple_self_signed(hosts.to_vec()).map_err(io::Error::other)?;
        fs::create_dir_all(dir)?;
        fs::write(&cert_path, cert.pem())?;
        fs::write(&key_path, signing_key.serialize_pem())?;
    }
    let cert = CertificateDer::from_pem_file(&cert_path).map_err(io::Error::other)?;
    let key = PrivateKeyDer::from_pem_file(&key_path).map_err(io::Error::other)?;
    let config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .map_err(io::Error::other)?
        .with_no_client_auth()
        .with_single_cert(vec![cert], key)
        .map_err(io::Error::other)?;
    Ok(Arc::new(config))
}
