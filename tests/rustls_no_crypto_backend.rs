#![cfg(all(
    feature = "__rustls",
    not(any(feature = "rustls-ring", feature = "rustls-aws-lc"))
))]
#![expect(clippy::tests_outside_test_module, reason = "Integration tests")]

use rustls::crypto::aws_lc_rs;
use tower_proxy::client;

#[test]
fn rustls_default_without_crypto_backend_uses_the_installed_provider() {
    // `install_default()` sets the provider for the whole test process, so this file contains only this test
    aws_lc_rs::default_provider()
        .install_default()
        .expect("another crypto provider is already installed");

    let _client: client::Client<_, String> = client::rustls_default();
}
