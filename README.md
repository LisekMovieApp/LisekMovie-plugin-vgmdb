# LisekMovie-plugin-vgmdb

VGMdb metadata provider extension for [LisekMovie](https://github.com/LisekMovieApp/LisekMovie-app), the self-hosted video-on-demand server.

| | |
|---|---|
| Provider key | `vgmdb` |
| Covers | Music (soundtracks, game music) |
| Status | Skeleton — registered, returns no results yet |
| API key | None |
| Fix match ids | `vgmdb:` ids are reserved for albums |

## What it does

Registered skeleton for the coming audio libraries. Film and series questions return nothing without any request.

**TODO:** album / artist search and lookup (via the vgmdb.info JSON mirror) once `lisek-plugin-api` has audio item kinds.

## How it plugs in

The crate implements `lisek_plugin_api::MetadataProvider` and is compiled into `lisek-server` as a Cargo path dependency — there is no runtime plugin loading. Clone it **next to** `LisekMovie-app`:

```
LisekMovie/
  LisekMovie-app/
  LisekMovie-plugin-vgmdb/
  ...
```

The server lists the provider under **Admin → Plugins** (disabled by default). Turn it on, add the key if it needs one, and set its priority — globally, or per library (for example AniList or aniDB first in an anime library). `install-linux.sh` and `update-linux.sh` clone and update it with the other modules.

## Development

```bash
cargo clippy --all-targets -- -D warnings
cargo test
```

Tests run against a local `wiremock` server; nothing calls the real service.

## License

[PolyForm Noncommercial 1.0.0](https://github.com/LisekMovieApp/LisekMovie-app/blob/main/LICENSE), as LisekMovie itself.
