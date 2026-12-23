//! I2P transport for [iroh](https://docs.rs/iroh).
//!
//! Dysis carries iroh's QUIC connections on I2P datagrams through an
//! [emissary](https://docs.rs/emissary-core) router running in the same
//! process, and provides a privacy preset that turns off iroh's
//! IP-revealing paths.
