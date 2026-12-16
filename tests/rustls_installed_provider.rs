#![cfg(feature = "rustls-webpki-roots")]
#![expect(clippy::tests_outside_test_module, reason = "Integration tests")]

use rustls::crypto::aws_lc_rs;
use tower_proxy::client;

#[test]
#[should_panic(expected = "cannot build the TLS config with webpki roots")]
fn rustls_default_uses_the_installed_provider() {
    let mut provider = aws_lc_rs::default_provider();

    // without cipher suites, the provider does not support the safe default protocol versions of `rustls`
    provider.cipher_suites.clear();

    // `install_default()` sets the provider for the whole test process, so this file contains only this test
    provider
        .install_default()
        .expect("another crypto provider is already installed");

    let _client: client::Client<_, String> = client::rustls_default();
}
