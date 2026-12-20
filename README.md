# Dysis

An I2P transport for [iroh](https://github.com/n0-computer/iroh). Dysis runs the
[emissary](https://github.com/eepnet/emissary) I2P router inside your application,
so iroh apps can connect over I2P without a separately installed router.

**Status:** proposal stage for an [NLnet Restack](https://nlnet.nl/restack/) grant.
No code yet. Feedback welcome via issues.

## Planned work

1. **Transport:** an iroh custom transport that talks to an in-process emissary
   router over SAMv3.
2. **Privacy preset and leak audit:** a preset that turns off iroh's IP-revealing
   paths (IP transports, relays, address lookup, portmapper), and a CI harness that
   fails on any egress other than the router's own I2P traffic and reseeding.
3. **Threat model:** what Dysis protects and what it doesn't.
4. **Adoption:** an integration guide, examples, dumbpipe over I2P, and a small
   panel of iroh app developers testing the guide.
5. **Measurements:** QUIC tuning for high-latency tunnels and published baseline
   numbers with reproducible scripts.

Dysis adds no new cryptography. I2P's own
[threat model](https://i2p.net/en/docs/overview/threat-model/) applies.

## License

Apache-2.0 or MIT, at your option.
