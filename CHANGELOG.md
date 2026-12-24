# changelog

## [0.2.1] - 2026-12-24

first 0.2 release on crates.io. 0.2.0 was only tagged.
tested against cider 4.1.0.

### breaking

- `PlayParams` has a new public field. add `catalog_id: None` to existing struct literals.

### added

- `PlayParams::catalog_id` and `PlayParams::shareable_id()` expose a library track id that works across accounts.
- `Event::Lagged` reports events lost when the consumer falls behind.
- `request_token` example shows how to get an api token through cider's approval prompt.

### security

- disabled redirects and system proxies to prevent api token leaks.
- `catalog().raw()` paths containing `..` can no longer reach other cider endpoints.

### fixed

- all v1 calls return `CiderError::Unauthorized` for rejected tokens (401 or 403).
- v1 `now_playing()`, `get_queue()`, `get_volume()` and the repeat, shuffle and autoplay getters now report error statuses correctly.
- v1 `now_playing()` no longer returns a nameless track when nothing is loaded in cider 4.
- nulls, floats and other numbers in track metadata no longer cause the track or queue to disappear.
- v2 `now_playing()` returns an error instead of `None` when a loaded track cannot be parsed.
- a dropped connection while reading a v2 error no longer produces `CiderError::Unsupported`.
- missing paging totals are no longer reported as `0`.
- the event stream no longer hangs when cider stops reading.

### docs

- documented `add_later` ordering, `play_url` links and `previous` behavior after a jump.

## [0.2.0] - 2026-11-11

added support for cider 4's v2 api. existing v1 methods are unchanged and work on cider 2, 3 and 4.
tested against cider 4.0.40.

### breaking

- `CiderError` is now `#[non_exhaustive]`. exhaustive `match` expressions need a wildcard arm.

### added

- `CiderClient::v2()` provides access to cider 4's `/api/v2`.
- `playback()` provides a one-shot `snapshot`, `state`, `time`, `audio_quality`, transport controls, `play_collection`, playback rate, `set_repeat`, `set_shuffle` and `set_autoplay`.
- `queue()` supports paginated `list`, `position`, `jump`, `add_next`, `add_later`, `remove`, `move_item`, `clear` and smart queue optimizer.
- `audio()` provides getters and partial-update setters for volume, crossfade, automix, dolby atmos, listening mode, radio sound, host audio capture and normalization.
- `library()` supports status, add/remove, love/dislike and rating for the current track.
- `library()` paginates playlists, albums, artists, songs and recently added items.
- `playlists()` supports creating and renaming playlists, editing track order and contents, viewing history and restoring earlier versions.
- `catalog()` supports apple music catalog searches, lookups and read-only raw requests.
- `lyrics()` fetches lyrics for the current track or any song, community variations and translations.
- `config()` and `config_path()` provide read-only access to cider settings.
- `client_tokens()` returns musickit tokens and redacts them in `Debug` output.
- `request_auth()` and `request_auth_with_image()` request a scoped api token through cider's approval prompt.
- `plugins().install()` installs a plugin from a `.zip` url with the user's consent.
- the `events` cargo feature is off by default and adds `tokio-tungstenite`.
- `v2().events()` connects to cider's socket.io channel and yields typed events for the current track, playback state and position, transitions, volume, repeat, shuffle, audio settings, queue and playlist writes.
- unknown events yield `Event::Other`.
- `CiderClient::server_info()` detects v2 support and returns `None` on older cider versions.
- `CiderError::Server { status, code, message, retry_after }` represents structured v2 errors.
- `CiderError::code()` exposes the error code.
- `CiderError::Unsupported` reports v2 calls to cider versions without v2 support.
- `CiderError::Interrupted` reports v2 connections closed by cider before it replies.
- cider 4.0 closes connections after 30 seconds, which can affect `request_auth`, `plugins().install()` and `lyrics().translations()`.
- added `CiderClient::queue_change_to_index()` to v1.
- ci checks formatting, clippy, tests, docs and the minimum supported rust version.

### changed

- `CiderClient` no longer prints the api token in `Debug` output.
- raised the minimum supported rust version from 1.75 to 1.85 because current dependencies require the 2024 edition.

### fixed

- corrected the v1 docs for `queue_move_to_position` and `queue_remove_by_index` to use zero-based indices.
- corrected the auth header in the crate docs from `apitoken` to `apptoken`.
- fixed a broken link to cider docs in `README`.

## [0.1.1] - 2026-02-19

### fixed

- changed the auth header from `apitoken` to `apptoken` to fix silent rejection of `with_token()` requests.

### added

- hidden `CiderClient::with_base_url()` lets tests point the client at arbitrary urls.
- added 42 unit tests, 55 mock integration tests using `wiremock` and 17 integration tests against a real instance.

## [0.1.0] - 2026-02-19

initial release.

[0.2.1]: https://github.com/giorgiobrullo/cider-api/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/giorgiobrullo/cider-api/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/giorgiobrullo/cider-api/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/giorgiobrullo/cider-api/releases/tag/v0.1.0