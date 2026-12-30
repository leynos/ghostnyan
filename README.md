# Ghost Nyan

Lead four operatives into a New York tenement. Reach two detained residents,
take the registry from the roof and get the carrier out in ten rounds. Each
victory opens another district and keeps the cleared mission available for
replay.

```sh
cargo run
```

**Flashing lights** are on by default. The first screen lets you disable them
before the title appears. You can also change **Options → Strobe effects**.

![Ghost Nyan with Start Campaign selected](docs/production/campaign.jpg)

Read the [player guide](docs/users-guide.md#play-the-campaign) for setup,
controls and save locations, or browse the
[29 missions](docs/location-guide.md).

This project relies on the Polonius alpha borrow checker, the default on the
dated nightly pinned in `rust-toolchain.toml`. See
[the Polonius policy](docs/polonius.md) for the compiler and API contract.

## Documentation

- [Documentation contents](docs/contents.md)
- [User guide](docs/users-guide.md)
- [Developer guide](docs/developers-guide.md)
