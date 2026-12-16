#![cfg_attr(
    not(any(feature = "https", feature = "nativetls", feature = "__rustls")),
    doc = "Includes helper functions to build [`Client`]s, and some re-exports from [`hyper_util::client::legacy`]."
)]
#![cfg_attr(
    all(
        any(feature = "https", feature = "nativetls"),
        not(feature = "__rustls")
    ),
    doc = "Includes helper functions to build [`Client`]s, and some re-exports from [`hyper_util::client::legacy`] or [`hyper_tls`]."
)]
#![cfg_attr(
    all(
        feature = "__rustls",
        not(any(feature = "https", feature = "nativetls"))
    ),
    doc = "Includes helper functions to build [`Client`]s, and some re-exports from [`hyper_util::client::legacy`] or [`hyper_rustls`]."
)]
#![cfg_attr(
    all(any(feature = "https", feature = "nativetls"), feature = "__rustls"),
    doc = "Includes helper functions to build [`Client`]s, and some re-exports from [`hyper_util::client::legacy`], [`hyper_tls`], or [`hyper_rustls`]."
)]
//!
#[cfg(feature = "__rustls")]
use std::sync::Arc;

use hyper::body::Body as HttpBody;
#[cfg(feature = "__rustls")]
#[cfg_attr(docsrs, doc(cfg(feature = "rustls")))]
pub use hyper_rustls::HttpsConnector as RustlsConnector;
#[cfg(feature = "https")]
#[cfg_attr(docsrs, doc(cfg(feature = "https")))]
pub use hyper_tls::HttpsConnector;
#[cfg(feature = "nativetls")]
#[cfg_attr(docsrs, doc(cfg(feature = "nativetls")))]
pub use hyper_tls::HttpsConnector as NativeTlsConnector;
use hyper_util::client::legacy::connect::Connect;
pub use hyper_util::client::legacy::connect::HttpConnector;
pub use hyper_util::client::legacy::{Builder, Client};
#[cfg(any(feature = "rustls-ring", feature = "rustls-aws-lc"))]
use rustls::crypto;
#[cfg(feature = "__rustls")]
use rustls::crypto::CryptoProvider;

/// Default [`Builder`].
#[must_use]
pub fn builder() -> Builder {
    Builder::new(hyper_util::rt::TokioExecutor::new())
}

/// With the default [`hyper_util::client::legacy::connect::HttpConnector`].
#[must_use]
pub fn http_default<B>() -> Client<HttpConnector, B>
where
    B: HttpBody + Send,
    B::Data: Send,
{
    Builder::new(hyper_util::rt::TokioExecutor::new()).build_http()
}

/// Alias to [`nativetls_default()`].
#[cfg(any(feature = "https", feature = "nativetls"))]
#[cfg_attr(docsrs, doc(cfg(any(feature = "https", feature = "nativetls"))))]
#[inline]
#[must_use]
pub fn https_default<B>() -> Client<NativeTlsConnector<HttpConnector>, B>
where
    B: HttpBody + Send,
    B::Data: Send,
{
    nativetls_default()
}

/// With the default [`hyper_tls::HttpsConnector`].
#[cfg(feature = "nativetls")]
#[cfg_attr(docsrs, doc(cfg(feature = "nativetls")))]
#[must_use]
pub fn nativetls_default<B>() -> Client<NativeTlsConnector<HttpConnector>, B>
where
    B: HttpBody + Send,
    B::Data: Send,
{
    Builder::new(hyper_util::rt::TokioExecutor::new()).build(NativeTlsConnector::new())
}

/// With the default [`hyper_rustls::HttpsConnector`].
///
/// The config is determined as follows. I think the cert root is similar to the `reqwest` crate.
///
/// 1. Crypto provider
///
/// - if [`CryptoProvider::get_default()`](rustls::crypto::CryptoProvider::get_default()) returns a
///   provider, then use that provider;
/// - otherwise, if the feature `rustls-aws-lc` is enabled, then use
///   [`rustls::crypto::aws_lc_rs::default_provider()`][aws-lc-rs-provider];
/// - otherwise, if the feature `rustls-ring` ([deprecated](crate#deprecation-of-rustls-ring)) is enabled, then use
///   [`rustls::crypto::ring::default_provider()`][ring-provider];
/// - otherwise, `rustls_default()` panics.
///
/// 2. Cert roots
///
/// - if the feature `rustls-webpki-roots` is enabled, then use
///   [`HttpsConnectorBuilder::with_provider_and_webpki_roots()`](hyper_rustls::HttpsConnectorBuilder::with_provider_and_webpki_roots());
/// - if `rustls-webpki-roots` is disabled and `rustls-native-roots` enabled, then
///   [`HttpsConnectorBuilder::with_provider_and_native_roots()`](hyper_rustls::HttpsConnectorBuilder::with_provider_and_native_roots());
/// - otherwise compilation fails.
///
/// The feature `rustls` is equivalent to `rustls-webpki-roots`.
///
/// 3. Scheme
///
/// HTTPS only.
///
/// 4. HTTP version
///
/// - if the feature `http1` is enabled, then call
///   [`HttpsConnectorBuilder::enable_http1()`](hyper_rustls::HttpsConnectorBuilder::enable_http1());
/// - if the feature `rustls-http2` is enabled, then call
///   [`HttpsConnectorBuilder::enable_http2()`](hyper_rustls::HttpsConnectorBuilder::enable_http2()).
///
/// This is not exclusive: if both features are enabled, then both methods are called.
///
/// # Panics
///
/// - Panics if [`CryptoProvider::get_default()`](rustls::crypto::CryptoProvider::get_default())
///   returns `None`, and `rustls-aws-lc` and `rustls-ring` are disabled.
/// - Panics if the crypto provider does not support the safe default protocol versions of `rustls`.
/// - Panics if `rustls-native-roots` is enabled, `rustls-webpki-roots` is disabled, and the platform
///   has no native root CA certificates.
///
#[cfg_attr(
    feature = "rustls-aws-lc",
    doc = "[aws-lc-rs-provider]: rustls::crypto::aws_lc_rs::default_provider"
)]
#[cfg_attr(
    not(feature = "rustls-aws-lc"),
    doc = "[aws-lc-rs-provider]: https://docs.rs/rustls/0.23/rustls/crypto/aws_lc_rs/fn.default_provider.html"
)]
#[cfg_attr(
    feature = "rustls-ring",
    doc = "[ring-provider]: rustls::crypto::ring::default_provider"
)]
#[cfg_attr(
    not(feature = "rustls-ring"),
    doc = "[ring-provider]: https://docs.rs/rustls/0.23/rustls/crypto/ring/fn.default_provider.html"
)]
#[cfg(feature = "__rustls")]
#[cfg_attr(docsrs, doc(cfg(feature = "rustls")))]
#[must_use]
pub fn rustls_default<B>() -> Client<RustlsConnector<HttpConnector>, B>
where
    B: HttpBody + Send,
    B::Data: Send,
{
    let provider = CryptoProvider::get_default()
        .map_or_else(|| Arc::new(fallback_crypto_provider()), Arc::clone);

    let conn = hyper_rustls::HttpsConnectorBuilder::new();
    #[cfg(feature = "rustls-webpki-roots")]
    let conn = conn
        .with_provider_and_webpki_roots(provider)
        .expect("cannot build the TLS config with webpki roots");
    #[cfg(all(not(feature = "rustls-webpki-roots"), feature = "rustls-native-roots"))]
    let conn = conn
        .with_provider_and_native_roots(provider)
        .expect("cannot build the TLS config with native roots");
    #[cfg(any(feature = "rustls-webpki-roots", feature = "rustls-native-roots"))]
    let conn = conn.https_only();
    #[cfg(feature = "http1")]
    let conn = conn.enable_http1();
    #[cfg(feature = "rustls-http2")]
    let conn = conn.enable_http2();
    Builder::new(hyper_util::rt::TokioExecutor::new()).build(conn.build())
}

#[cfg(feature = "rustls-aws-lc")]
fn fallback_crypto_provider() -> CryptoProvider {
    crypto::aws_lc_rs::default_provider()
}

#[cfg(all(feature = "rustls-ring", not(feature = "rustls-aws-lc")))]
#[expect(
    deprecated,
    reason = "the ring provider is necessary for the `rustls-ring` feature"
)]
fn fallback_crypto_provider() -> CryptoProvider {
    crypto::ring::default_provider()
}

#[cfg(all(
    feature = "__rustls",
    not(any(feature = "rustls-ring", feature = "rustls-aws-lc"))
))]
fn fallback_crypto_provider() -> CryptoProvider {
    panic!(
        "`CryptoProvider::get_default()` returned `None`: call `CryptoProvider::install_default()` before `rustls_default()`, for example `rustls::crypto::aws_lc_rs::default_provider().install_default().unwrap()`, or enable the `rustls-aws-lc` or `rustls-ring` feature"
    );
}

/// Default builder and given connector.
pub fn with_connector_default<C, B>(conn: C) -> Client<C, B>
where
    C: Connect + Clone,
    B: HttpBody + Send,
    B::Data: Send,
{
    Builder::new(hyper_util::rt::TokioExecutor::new()).build(conn)
}
