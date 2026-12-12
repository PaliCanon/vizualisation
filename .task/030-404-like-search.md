# 030 The 404 page looks like search's
status: merged on main on 2026-12-12 (the user: "go"), rank: 2, difficulty 2, impact 2
level: light
request: the user, 2026-12-12: "lance une lane pour que tout les 404 ressemble a celui du search"
repository: vizualisation

## Summary
The 404 here already had search's markup, classes and strings (the `notfound_*` keys of search-front's
catalogue, same in en, fr, vi: eyebrow `404`, title `Anattā`, the body word for word). One line differed:
the brand above the title read `Suttas Map` (the catalogue's `brand`); it now says `PaliCanon` literally, as
search's does, next to the lotus. The home link keeps the site's own wording (`Return to the map`,
`Revenir à la carte`, `Trở về bản đồ`) and goes to `/` (or the fragment's base in the PaliCanon app). The
site's header and footer, the 404 status and `noindex` stay. The head title stays `Anattā · Suttas Map`
(the site's document-title format). The `brand` key stays (the catalogue, the map's own header).

## Retro

One lead, four lanes (one per repository), screenshots before and after at 1280 and 390 px. What
it taught: lanes building Rust in parallel need a private `CARGO_TARGET_DIR` each (the shared
`~/.cache/cargo-target` gave lock waits and doc-tests failing to compile) and free ports checked
before a server starts; headless Chrome lays out a 390 px window at about 500 px, so a phone
screenshot looks cut on the right (search's live page too). The 404 column is now copied in four
places: a ui-lib component is the follow-up if it changes again.

## Log
| date | step | result |
|---|---|---|
| 2026-12-12 | red | router::tests::the_404_reads_as_searchs_in_each_language: `assert!(column.contains("PaliCanon</a>"))` failed, the column read `<img ...>Suttas Map</a>` |
| 2026-12-12 | checks | fmt: exit 0, leptosfmt: exit 0, clippy-ssr/hydrate/csr-wasm/csr-host/map-host/map-wasm: exit 0 each, test-ssr: exit 101 (lib 303 passed with the new test; first run 4 smoke tests in site_scripts failed under load, 39 passed on rerun with --no-fail-fast; the doctest target fails on generated i18n code, outside this change), test-csr: exit 0, test-map: exit 0, doc-ssr/doc-map/doc-map-wasm: exit 0, deny: exit 1 (new advisories RUSTSEC-2026-0594 cookie, -0649 and -0650 serde_json in Cargo.lock; not touched), bundle: exit 0, script-workflows-test/workflows/no-js/audio/manifest: exit 0. Skipped: csr tests in headless Chrome (no chromedriver), MSRV 1.88 (toolchain absent), coverage, tofu |
| 2026-12-12 | screenshots | /private/tmp/claude-502/-Users-lsh-projects-palicanon/86b613a5-2c56-4bb1-8f35-ae4e7e746042/scratchpad/404/shots/vizualisation-local-after-1280.png, vizualisation-local-after-390.png (release binary on 127.0.0.1:3391: 3301 was taken by another service); 404 in en, fr, vi by Accept-Language |
