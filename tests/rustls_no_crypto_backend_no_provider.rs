#![cfg(all(
    feature = "__rustls",
    not(any(feature = "rustls-ring", feature = "rustls-aws-lc"))
))]
#![expect(clippy::tests_outside_test_module, reason = "Integration tests")]

use tower_proxy::client;

#[test]
#[should_panic(expected = "`CryptoProvider::get_default()` returned `None`")]
fn rustls_default_without_crypto_backend_or_installed_provider() {
    let _client: client::Client<_, String> = client::rustls_default();
}
