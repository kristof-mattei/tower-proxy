#![cfg(all(feature = "rustls-ring", feature = "rustls-aws-lc"))]
#![expect(clippy::tests_outside_test_module, reason = "Integration tests")]

use tower_proxy::client;

#[test]
fn rustls_default_with_both_crypto_backends() {
    let _client: client::Client<_, String> = client::rustls_default();
}
