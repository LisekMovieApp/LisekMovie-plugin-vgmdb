# LisekMovie-plugin-vgmdb

VGMdb metadata provider extension for [LisekMovie](https://github.com/LisekMovieApp/LisekMovie-app), the self-hosted video-on-demand server.

| | |
|---|---|
| Provider key | `vgmdb` |
| Covers | Music (soundtracks, game music) |
| Status | Skeleton: registered, returns no results |
| API key | None |
| Fix match ids | `vgmdb:` ids are reserved for albums |

## What it does

Nothing yet: `lisek-plugin-api` has no music item kinds. Film and series questions are answered with nothing and without any request.

Extra data for later (`item_external_metadata`): none.

What every plugin can and cannot do: [docs/WTYCZKI_STAN.md](docs/WTYCZKI_STAN.md) (Polish).

## Terms of the source

VGMdb has no official API that we know of; the community mirror `vgmdb.info` reads its pages. Permission should be settled before anything is written here.

## How it plugs in

The crate implements `lisek_plugin_api::MetadataProvider` and is compiled into `lisek-server` as a Cargo path dependency; there is no runtime plugin loading. Clone it **next to** `LisekMovie-app`:

```
LisekMovie/
  LisekMovie-app/
  LisekMovie-plugin-vgmdb/
  ...
```

The server lists the provider under **Admin → Plugins**. Turn it on, add the key if it needs one, test the connection, and set its priority, globally or per library. A plugin that is off makes no requests.

## Development

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo deny check licenses sources bans
```

Tests run against a local mock server; nothing calls the real service.

## License

[MIT](LICENSE), like LisekMovie itself.
