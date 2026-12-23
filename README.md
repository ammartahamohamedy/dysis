# Dysis

An I2P transport for [iroh](https://github.com/n0-computer/iroh). iroh's QUIC
connections run directly on I2P's native datagrams, with no TCP stream underneath.
Dysis runs the [emissary](https://github.com/eepnet/emissary) I2P router inside
your application, so users install one app.

**Status:** proposal stage for an [NLnet Restack](https://nlnet.nl/restack/) grant.
No code yet. Feedback welcome via issues.

## Roadmap

### Phase 1: core (first grant)

1. **Transport:** an iroh custom transport that carries QUIC on I2P datagrams,
   talking to an in-process emissary router over SAMv3.
2. **Upstream work:** Datagram3 and the other changes the transport needs in
   emissary; Datagram2 and Datagram3 in yosemite; a registry entry in iroh.
3. **Privacy preset:** turns off iroh's IP-revealing paths (IP transports,
   relays, address lookup, portmapper).
4. **Leak audit in CI:** a harness that fails the build on any egress other than
   the router's own I2P traffic and reseeding. Only its allow-list is
   I2P-specific, so the method can audit other iroh transports too.
5. **Assurance:** fuzzing of every parser of untrusted input, and bounded proofs
   (Kani) for the address and token codecs.
6. **Threat model:** what Dysis protects and what it doesn't.
7. **Adoption:** dumbpipe over I2P, an integration guide, and echo and
   file-transfer examples.
8. **Measurements:** published baseline numbers with data and reproducible
   scripts.

### Phase 2: adoption testing and tuning

- **Developer panel:** iroh app developers add Dysis by following the guide, in
  two rounds, with anonymised findings published.
- **Performance:** QUIC tuning for multi-second round trips, measured against
  the published baseline.
- **iroh 2.x:** migration and releases.

### Beyond

- **Blob tickets with custom addresses** upstream in iroh-blobs, and sendme over
  I2P.
- **A comparison of iroh's Tor, Nym and I2P transports** on the same harness.
- **External SAM routers:** tested support for Java I2P and i2pd.
- **Mobile:** Android and iOS support for the in-process router.
- **Traffic-analysis resistance:** padding and optional cover traffic.
- **An in-process client API for emissary**, if its maintainer wants one, to
  remove the loopback SAM port.
- **Router-authenticated datagrams**, if I2P adds them, to drop Dysis's own token.
- **An independent security audit** and integrations into real iroh apps.

Dysis adds no new cryptography. I2P's own
[threat model](https://i2p.net/en/docs/overview/threat-model/) applies.

## License

Apache-2.0 or MIT, at your option.
