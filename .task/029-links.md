# 029 Links: a text's page names its view, and links to its recording

status: merged on main, 2026-12-12 (one squash, e92e563); pushed, in prod since v0.2.12 (2026-12-12)
rank: 8 (difficulty 5: four slices, the head memo shared by the site and the fragment, a list of another site's texts committed here, a browser test nobody here can run without fetching a chromedriver; impact 8 by the floor of `docs/prompts/rank.md`: the title of every one of 8,268 production pages changes, the one line a search result shows)
level: standard
request: the user, 2026-12-11: "Jaimerai faire une passe SEO sur mes sites […] tu me fais un plan?"; the plan's step 5 (links between the sites text by text, titles of the map's own); on 2026-12-12 the user took: the titles `Parallels of DN 7 Jāliyasutta: With Jāliya · Suttas Map` (`/<uid>`) and `Texts similar to DN 7 Jāliyasutta: With Jāliya · Suttas Map` (`/sim/<uid>`); a link from a text's panel to its recording on audio.palicanon.app; the browser test of a neighbour card's click that 028 left out. Refused: links from the search site's results
repository: vizualisation · branch `feat/vizualisation-links` · worktree `wt/vizualisation-029-links/vizualisation` (from local `main` c1561c4, two commits ahead of `origin/main`)
studio: project `4focg1ii7uzp` (PaliCanon) · conversation `m762me8aaw3r` (`vizualisation-029-links`) · threads grounded `cb9b793f704b`, design `6aa46931f498`, planner `8b268433d0b5`, ast-target `164d1b030269`, impl `c7ffee9bed54`, review `7b6106de7212`, process `7e2746518e6f`, retro `94e106d63cb7` · design diagram `l83rol8n4t7e` (#129): v1 the area as it is, v4 the TARGET (v2 nodes and v3 edges as first drawn, v4 after the voices' reading); pointer on v1, untouched

## Summary

A text's page on the map is titled like audio's page for the same text, up to the brand, with
an em dash: `DN 7 Jāliyasutta: With Jāliya — Suttas Map`. Two sites, one title, and the title
does not say what the map shows. And a reader of DN 7 on the map cannot reach its recording.

This task:

- titles a text's page by what it shows: `Parallels of DN 7 Jāliyasutta: With Jāliya · Suttas
  Map` in the SuttaCentral view, `Texts similar to DN 7 Jāliyasutta: With Jāliya · Suttas Map`
  in the similarity view, in the reader's language (French and Vietnamese are new copy);
- adds to a text's panel, beside "Read on SuttaCentral", a link to its recording on
  audio.palicanon.app (`/s/<uid>`), for the 4,167 texts audio has; none for the others;
- writes the browser test of a neighbour card's click (`app/tests/csr.rs`), left by 028;
- puts one interface choice to the user: the first neighbours' section open when a text opens.

Rank: difficulty 5, impact 8 (the floor: every text page's production title), so 8.

Out of scope: links from search's results (refused by the user); audio's side, the pill "DN 7
on the map" (audio task 008, building); the live check of the links (www task 021, planning:
a request is made to it here); `lastmod`, structured data per text, addresses per language.

## Grounded context and impact

Read in the worktree at c1561c4 on 2026-12-12. Counts: the committed `public/graph.json` and
`graph-sim.json` against audio's live catalogue (`https://media.palicanon.app/catalogue.json`,
fetched 2026-12-12, 2,361,572 bytes, etag `c268e65d5375221b3c7cafaef1e3feb0`, `generated_at`
2026-11-27T17:07:05Z), by a Python read of both (`python3 -I`, the catalogue's
`collections[].groups[].suttas[].uid` and `tracks`, the graphs' `nodes[][0]`).

| What | Where | Today |
| --- | --- | --- |
| The title | `app/src/map/first.rs:100-113` `text_title(reference)` | `{acronym} {pali}: {title} — Suttas Map`, or `{acronym} {pali} — Suttas Map` without a title of its own; no view, no language |
| Its one caller | `app/src/map/live.rs:470-490`, the `head` memo | a text open: `text_title`, `description::text(locale, …)`, `address(canonical(&uid), …)`; tracks `t.locale()`, `uid`, `panel`; else the home's title and description |
| The head rendered | `app/src/map/live.rs:785-797` → `MapHead::Page` (`app/src/fragment.rs:100-115`) → `head::site_map_head` (`app/src/head.rs:40-52`) → `PageHead` (`:25-35`, `<Title>`, `og:title`) | re-run on every change of the memo: a move inside the page and a language switch change the title without a load |
| Is a text in the view shown | ssr and first frame: `first.rs:174-192` (`index_in_view`, `shown_in`); browser: `live.rs:422-451` (`l.index.get(&uid)`, else `panel_without_links` from another view) | a text absent from the address's view is shown without neighbours (`/ds1.1`: a text only in the similarity view) |
| The strings | `app/locales/{en,fr,vi}.json:21-24` `head_*`; `app/STRINGS.md:145-150` `### head` | no title key for a text; `brand` "Suttas Map" in all three; `head_home_title` `Suttas Map — the links …` and `head_notfound_title` `Anattā — Suttas Map`, each with an em dash |
| The panel's heading | `app/src/map/ui/panel.rs:218-236` `PanelHeading` | reference, summary, then one row: the place, `ReadLink` to `read_href(uid)` (`:114-117`, `https://suttacentral.net/{uid}`, `encode_component`) labelled `panel_read` |
| The read link | `app/src/map/ui/text_ref.rs:135-156` `ReadLink` | `<a target="_blank" rel="noopener">` + `↗` `aria-hidden`; a followed link |
| Audio in the map | `grep -rni audio app/src` | the rail's entry and `catalogue.rs:93` only; no data says which texts have a recording |
| The sections | `app/src/map/ui/section.rs:34-83` `Section`; ordered by `graph.types` (`panel.rs:69-88`) | closed (`RwSignal::new(false)`); after hydrating, `localStorage["suttasmap.section.v2.<type>"] == "1"` opens it; content rendered under `<div hidden>` |
| The types | `public/graph.json` `types`; `graph-sim.json` `types` | `full, sections, resembling, mentions, retells`; `similar` |
| The browser test | `app/tests/csr.rs:390-470`, one test, steps in order; `visit`, `location`, `text`, `host_element`, `until` | MN 10's panel reached at `:422-424`; no click on a card. Dev `web-sys` features `app/Cargo.toml:116-124`: no `MouseEvent`, `MouseEventInit` |
| CI | `.github/workflows/ci.yml:133-165` job `test (csr, headless Chrome)` | `CHROMEDRIVER="$CHROMEWEBDRIVER/chromedriver" cargo test --locked … --test csr`; `chromedriver` absent on this machine (`which`), Chrome 158.0.8127.109 and `wasm-bindgen-test-runner` present |
| Tests that pin the title | `app/src/app.rs:482-484` `each_route_has_its_title_and_canonical`, `:757`; `app/src/fragment/tests.rs:221-241` `the_head_renderer_gets_the_maps_head`; `app.rs:586`, `:933` (404) | the em-dash titles |

The texts, by recording:

| | Count |
| --- | --- |
| audio's suttas, each with one track (`en`, `sujato`) | 4,168 |
| of them, texts of the map | 4,167 (1,391 in the SuttaCentral view, all of them also in the similarity view; 2,776 only in the similarity view) |
| audio's text the map lacks | 1, `an4.106` (audio 008's `NOT_ON_MAP`) |
| ranges among the 4,167 (`sn12.72-81`) | 255 |
| the map's texts without a recording | 4,101 of 8,268 (`ds1.1`, `an1.17`) |
| the list, one uid per line | 32,042 bytes |

Live, 2026-12-12: `https://audio.palicanon.app/s/dn7` 200, `/s/ds1.1` 404.

Unknown: how Google weighs links under `hidden` (the folded sections); the wasm bundle's size
after the list is compiled in (measured at the Plan).

## Constraints and decisions

- The map's view code is shared by the site (ssr, hydrate) and the fragment the PaliCanon app
  mounts (csr): `MapHead`'s shape does not change; whatever the panel reads at run time exists
  in all three builds with no request.
- The map does not read audio's repository nor audio's catalogue at run time; CI never fetches
  (the data is committed, `CLAUDE.md`).
- What goes to another site is a real `<a href>` (`docs/conventions/ui-components.md`),
  followed (no `nofollow`).
- No em dash in new copy. New strings in `app/locales/{en,fr,vi}.json`, through `i18n-check`
  (`app/build.rs`), listed in `app/STRINGS.md`. New copy is the user's to validate.
- One `h1` per document (028), unchanged.
- Functions under 50 lines; `--locked`; the isolated toolchain; no JavaScript file.
- A browser test is shown red before it is green (by a mutation), on this machine.
- Human gates: the design, then the check on the branch. No push, no production without the
  user's word.

## Expected output

1. **Title, SuttaCentral view.** `GET /dn7`: `<title>` and `og:title` are `Parallels of DN 7
   Jāliyasutta: With Jāliya · Suttas Map`; fr `Parallèles de DN 7 Jāliyasutta : <its French
   title> · Suttas Map`; vi as the table below. A text without a title of its own: `Parallels
   of AN 1.17 · Suttas Map`.
2. **Title, similarity view.** `GET /sim/ds1.1`: `Texts similar to Ds 1.1 Tikamātikā · Suttas Map` (its acronym and Pāli title
   as `graph-sim.json` has them; a translated title, when the language has one, after a colon);
   `GET /sim/mn10` (in both views, shown here in the similarity view): `Texts similar to MN 10
   Satipaṭṭhānasutta: Mindfulness Meditation · Suttas Map`, its canonical still `/mn10`.
3. **Title of a text the view lacks.** `GET /ds1.1` (only in the similarity view, shown without
   neighbours): the similarity title, the view whose neighbours the text has (choice Q1).
4. **The title follows.** In a browser, a click on a neighbour, Back, a change of view and a
   language switch each change `document.title` with no load. In the fragment, `MapHead::Page`
   carries the new title.
5. **The recording's link.** `/dn7`'s panel holds, after "Read on SuttaCentral", one `<a
   href="https://audio.palicanon.app/s/dn7" target="_blank" rel="noopener">` with the read
   link's classes, the label of Q3 and the `↗` mark hidden from assistive technology; no
   `nofollow`. `/sim/sn12.72-81`: `href` `…/s/sn12.72-81`. `/ds1.1`, `/an1.17`: no such link.
   The label follows the language. The same in the fragment under `/map`.
6. **The list.** `app/src/map/audio_texts.txt`: a header naming its source URL, the
   catalogue's `generated_at` and the day it was read, then 4,167 uids, sorted, unique, each a
   text of the committed graphs; a test says so on the committed data.
7. **The click, in a browser.** `app/tests/csr.rs`: on `/map/mn10`, a plain click on DN 22's
   card is prevented, the address becomes `/map/dn22`, DN 22's panel shows with the trail `MN
   10 › DN 22`, no document load; a ctrl-click on a card is not prevented by the card. Seen red
   on this machine by two mutations, green after.
8. **The first section** (choice Q4): as the user decides.
9. **Unchanged.** Descriptions, canonicals, the sitemap, robots.txt, the `h1`, the share card,
   the JSON-LD, `MapHead`'s shape, the cards' links, the trail.

Checks: every `run:` of `.github/workflows/ci.yml` with its flags, all `--locked`, including
the csr browser job with a chromedriver matching the local Chrome; then `/`, `/dn7`,
`/sim/mn10`, `/ds1.1`, `/an1.17` fetched from the running build, their title and panel links
read; a headless Chrome at 1280 and 390 px: the title after a click, Back, the view and the
language switch; the recording link opens a new tab.

## Workflow contract

Current step: plan
Input: this file's Summary, Expected output and Design (the five choices settled below)
Artifact: `## Plan` (the slices, their files, their tests, their order) and one brief per slice
Target thread: planner, then impl
Next persona: `@sage:role-review` on the diff after the build
Validation gate: every check of the task's script `exit 0` on the tip but `deny` (red on main); the built branch served locally and its address given to the user, who checks it before any merge ("contruit puis lien pour que je verifie", 2026-12-12); no push and no production without their word

## Design

Diagram #129, v4 (v1 the area as it is; v2 and v3 the TARGET as first drawn; v4 after the
voices' reading). Validated by the user on 2026-12-12 ("contruit puis lien pour que je verifie", in answer to
the design, its five choices with the recommendation first, and the new strings): the pointer
is on v4. Q1 to Q5 are settled as recommended, each the first option below.

- **Titles.** `first::text_title(locale, reference, view)` (pure, every build): the name is the
  acronym and the Pāli title; only with a title of its own (not empty, not the Pāli title) it
  becomes `head_text_name_titled` (`{name}: {title}`, fr `{name} : {title}`); then
  `head_text_title_parallels` or `head_text_title_similar` with `{name}`. The head memo
  (`map/live.rs:470-490`) passes `title_view(view, in_view(uid), canonical(uid))` (pure: the
  view shown when it has the text, else the canonical one; `in_view` from
  `FirstRender.index_in_view` on the first frame, else the loaded view's index). The memo
  already tracks the language, the address and the panel, and `live.rs:785-797` re-renders
  `MapHead::Page` from it: the site's `<title>` and the fragment host's head follow a click,
  Back, a view change and a language switch with no load. `MapHead`'s shape is unchanged.
  Refused: English titles in every language (the page's `lang` and description are the
  reader's); the canonical view's title on every address (Q1's alternative).
- **Which texts have a recording.** `app/src/map/audio_texts.txt`, committed: a `#` header
  (source URL, the catalogue's `generated_at`, the read date), then the 4,167 uids, sorted.
  `map::audio` (every build) holds `AUDIO_TEXT_URL` (`https://audio.palicanon.app/s/`) and
  `recording(uid) -> Option<String>` by binary search over `include_str!`. Tests on the
  committed data: sorted, unique, 4,167, each a node of a committed graph, the header's three
  fields. `scripts/audio_texts.py` (stdlib, with its test in CI's scripts job) writes the list
  from a catalogue file, by hand; CI never fetches. Kept true live by www 021 (a request to
  that task, ⚪): `/dn7` links to audio's `/s/dn7`, which answers 200, and the list's count
  equals the live catalogue's texts on the map. Refused: reading audio's catalogue at run
  time or a request per page (2.3 MB or a call per view, cross-site, the map tied to audio's
  uptime); a field in `graph.json` or a new `MAP_FILES` file (changes `formats` and the
  fragment's contract for 32 KB a const holds); linking every text and letting audio answer
  404 (4,101 such links).
- **The link.** In `PanelHeading`'s row, after "Read on SuttaCentral", when `recording(uid)`
  is `Some`: the same `ReadLink` (`<a target="_blank" rel="noopener">`, same classes, `↗`
  hidden from assistive technology), followed (no `nofollow`), labelled `panel_listen` with
  the acronym (Q3), in the fragment too (Q5). A text audio lacks shows nothing in its place.
- **The browser test.** In `app/tests/csr.rs` after MN 10's panel (:422-424): a window marker
  set; a bubbling, cancelable `MouseEvent` click (button 0) on `#host li >
  a[href="/map/dn22"]`: `dispatch_event` returns false, the address becomes `/map/dn22`, the
  panel bar's trail holds `MN 10` then `DN 22`, the marker is still there (no document load).
  Then a ctrl-click on a card: a document-level listener records `defaultPrevented` false
  (and prevents, so the page stays). Dev `web-sys` gains `MouseEvent`, `MouseEventInit`. Seen
  red here with Chrome for Testing's chromedriver for the installed Chrome 158.0.8127.109 (in
  the scratchpad), ci.yml:159's command: M1, the card's handler does nothing (the router then
  navigates without history state and `trail_at`, `address.rs:115-126`, returns `[dn22]`);
  M2, `plain_click` always true (the ctrl-click is prevented).
- **The first section** (Q4): `Section` gains `open_by_default`, set on the first section; the
  signal starts at it and, after hydration, `remembered_or(storage, default)`: a stored `"0"`
  still folds it, `"1"` opens. First paint equal on server and browser.

The voices (thread `design`, seq 18 to 20): sage, role-design, six points: four taken as text
(Q2 and Q3 shown with their alternatives, `text_title`'s label, the read date in the header
test, Q4 and Q5 marked as the user's), one taken as text without a new edge (the memo to
`MapHead` edge exists since v1), one refused (viewports and routes belong to the Verify
probe, not the csr test). gemini, contract: three edges read; one taken (one const for
audio's address form, named to www 021), one without change (drift is caught by the committed
data test and www 021), one refused (it read chromedriver as absent; the TARGET fetches it
here). On Q4 gemini prefers folded (layout shift): checked, no shift at first paint but for a
reader who had closed that section; sage gave no preference. The choice stays the user's.

Choices for the user, recommendation first:

- Q1: the title names the view whose neighbours the panel shows (`/sim/mn10` "Texts similar
  to …", `/ds1.1` "Texts similar to …"). Else the canonical view's title everywhere.
- Q2: the home's and the 404's titles lose their em dash here (en `Suttas Map: the links
  between the suttas of the Pāli Canon`, fr `Suttas Map : les liens entre les suttas du Canon
  pāli`, vi `Suttas Map: mối liên hệ giữa các bài kinh trong Kinh tạng Pāli`; 404 `Anattā ·
  Suttas Map`). Else later.
- Q3: the label `Listen to DN 7` / `Écouter DN 7` / `Nghe DN 7`. Else `Listen on PaliCanon
  Audio` / `Écouter sur PaliCanon Audio` / `Nghe trên PaliCanon Audio`.
- Q4: the first neighbours' section open when a text opens, the reader's stored choice
  winning. Else folded, as today.
- Q5: the recording link in the PaliCanon app's fragment too. Else hidden there.

New strings (`{name}`, `{title}`, `{id}` are placeholders):

| key | en | fr | vi |
| --- | --- | --- | --- |
| `head_text_title_parallels` | `Parallels of {name} · Suttas Map` | `Parallèles de {name} · Suttas Map` | `Các bài kinh tương đương với {name} · Suttas Map` |
| `head_text_title_similar` | `Texts similar to {name} · Suttas Map` | `Textes semblables à {name} · Suttas Map` | `Các bài kinh giống {name} · Suttas Map` |
| `head_text_name_titled` | `{name}: {title}` | `{name} : {title}` | `{name}: {title}` |
| `panel_listen` | `Listen to {id}` | `Écouter {id}` | `Nghe {id}` |

## Plan

2026-12-12, at `8369011`, by reading the ranges named in each slice (no build run). Four
slices, run one after another in this worktree, each one commit, each test seen red before
green: a first red is an assertion failing on a stub that compiles (an empty `String`, `None`,
`false`), never a compile error; then one mutation per behaviour, in a file the slice owns (S4:
in `text_ref.rs`, which no slice changes), reverted. Briefs: `scratchpad/029/s{1..4}/brief.md`.

### Lanes

| Lane | Slice | Model | Files | Gate (checks of the script) |
| --- | --- | --- | --- | --- |
| s1 | Titles by view | Opus | `map/first.rs`, `map/live.rs`, `locales/*.json`, `catalogue.rs`, `STRINGS.md`, `app.rs` (tests), `fragment/tests.rs` (one test) | fmt, leptosfmt, clippy-ssr, -hydrate, -csr-wasm, -csr-host, test, test-csr, doc |
| s2 | Which texts have a recording | Sonnet | `map/audio.rs`, `map/audio_texts.txt`, `map/mod.rs`, `scripts/audio_texts{,_test}.py`, `ci.yml`, `README.md` | fmt, clippy ×4, test, test-csr, doc, scripts, + the new Python test |
| s3 | The panel: the link, the first section open | Opus | `map/ui/panel.rs`, `map/ui/section.rs`, `locales/*.json`, `STRINGS.md`, `fragment/tests.rs` (one test) | as s1 |
| s4 | The card's click in a browser | Opus | `tests/csr.rs`, `app/Cargo.toml` (dev `web-sys`) | fmt, clippy-csr-wasm, -csr-host, test-csr, the csr browser run |

Files in two slices, unavoidable: the three locale files and `STRINGS.md` (S1's head keys, S3's
`panel_listen`) and `fragment/tests.rs` (S1 changes `the_head_renderer_gets_the_maps_head`'s
pinned titles; S3 adds a test after `the_read_link_is_an_https_link_in_a_new_tab`, the one
module that renders a page both under `/map` and at the root). S3's brief names them by key and
function, not by line.

### S1 titles by view (Expected output 1-4, Q1, Q2)

- `first.rs:100-113` becomes `pub(crate) fn text_title(locale: Locale, reference: &TextRef,
  view: View) -> String` ("The document title of an open text in `locale`, named by `view`, the
  view whose neighbours its panel shows"), through `head_text_name_titled` (only with a title
  of its own) then `head_text_title_parallels` / `_similar`; new `pub(crate) fn
  title_view(view: View, in_view: bool, canonical: View) -> View` ("The view a text's title
  names: `view` when it has the text, else `canonical`"). Call form copied from
  `description.rs:34-41`.
- `live.rs:455-490`: an `in_view(uid)` closure mirroring the panel memo's branches (`ready`:
  the loaded `index` has the uid; else the server's `OpenedText.index_in_view.is_some()`); the
  memo passes `title_view(view.get(), in_view(&uid), canonical(&uid))`. `MapHead` unchanged.
- Strings: the three keys after `head_text_description` (`locales/*.json:24`);
  `head_home_title`, `head_notfound_title` (`:22-23`) per Q2. `catalogue.rs:87`
  `SAME_AS_ENGLISH` gains `("vi", "head_text_name_titled")` (vi equals en), 14 → 15.
- Tests: `first.rs` `a_texts_title_names_the_view_shown` (en, fr ` : `, vi, untitled AN 1.17, no
  `—`), `a_text_the_view_lacks_is_titled_by_its_canonical_view` (three cases); `app.rs`
  `a_texts_title_names_the_view_its_panel_shows` (`<title>` and `og:title` of `/mn10`, `/dn7`,
  `/an1.17`, `/sim/ds1.1`, `/ds1.1`).
- Titles pinned today, changed: `app.rs:483` → `Suttas Map: the links between the suttas of
  the Pāli Canon`; `app.rs:484` and `:757` (`/sim/mn10`) → `Texts similar to MN 10
  Satipaṭṭhānasutta: Mindfulness Meditation · Suttas Map`; `app.rs:586`, `:933` → `Anattā ·
  Suttas Map`; `fragment/tests.rs:231` → the `/sim/mn10` title above, `:240` → the new home
  title. Not changed: `site_scripts.rs:230`, `:542` (fixtures of a script test);
  `scripts/smoke.sh:134,235` and `rollout-check.sh:304` grep `<title>[^<]*Suttas Map`, still
  met.
- Red: stubs → the three tests fail on `assert_eq`. M1 `title_view` → `view`: the canonical
  test and `/ds1.1` fail. M2 the two keys swapped: the en test and `/mn10` fail. M3 `live.rs`
  passes `view.get()`: `/ds1.1`'s page title fails (the wiring).

### S2 which texts have a recording (Expected output 6)

- `app/src/map/audio_texts.txt`: four `#` lines (`# The texts with a recording on
  audio.palicanon.app, written by scripts/audio_texts.py.`, `# source:
  https://media.palicanon.app/catalogue.json`, `# generated_at: 2026-11-27T17:07:05Z`, `# read:
  2026-12-12`), then one uid per line, sorted by code point, a final newline.
- `map::audio` (public module, as `open_text`: no dead code before S3's caller): `pub const
  AUDIO_TEXT_URL`; private `LIST = include_str!("audio_texts.txt")`, `uids()` (lines not
  starting with `#`), `SORTED: LazyLock<Vec<&str>>`; `pub fn recording(uid: &str) ->
  Option<String>` ("Audio's page of `uid` when audio has a recording of it, else `None`"),
  `encode_component` as `read_href`.
- Counts checked by a read of the catalogue file (`grep`, `sort`, `comm` on its `"uid"` keys and
  the graphs' node rows): 4,168 distinct `collections[].groups[].suttas[].uid` (one entry per
  range, so a range counts once), 4,167 of them node uids of the two graphs (missing:
  `an4.106`), 1,391 in `graph.json` and all of those in `graph-sim.json`, 255 ranges, body
  32,042 bytes; 8,268 map texts. The design's numbers hold.
- Tests (`audio.rs`): `a_recorded_text_links_to_its_page_on_audio` (dn7, sn12.72-81 `Some`;
  ds1.1, an1.17, an4.106, `""`, the header line `None`), `the_list_is_sorted_unique_and_holds_4167_texts`,
  `the_header_names_its_source_and_dates`, ssr `every_listed_text_is_a_text_of_the_map` (1,391
  in `parallels`); `scripts/audio_texts_test.py`: a range once and an off-map uid dropped, the
  exact render, the committed file equals `render` of its own header and body. `ci.yml`'s
  `scripts` job runs the new test (`check_workflows.py` requires it); README's checks and data
  table name the list.
- Red: `recording` stubbed `None` → the first test. M1 `uids()` without the `#` filter → count
  and header tests. M2 `listed` without the intersection → the Python range test.

### S3 the panel: the recording's link and the first section (Expected output 5, 8; Q3-Q5)

- `panel.rs:225-243` `PanelHeading`: after the `ReadLink` to SuttaCentral, `recording(&uid).map(|href|
  <ReadLink href>{panel_listen, id = acronym}</ReadLink>)`: same component, so same classes,
  `target="_blank" rel="noopener"`, `↗` `aria-hidden`; nothing when `None`. Site and fragment
  render the same component.
- `section.rs`: `remembered_or<E>(read, default: bool) -> bool` (`"1"` open, `"0"` folded,
  else `default`) replaces `remembered`; `Section` gains `#[prop(optional)] open_by_default:
  bool`, `RwSignal::new(open_by_default)`, the hydrate effect `remembered_or(.., open_by_default)`;
  `panel.rs:146-158` and `:247-273` pass `k == 0`. Server and browser paint the same first frame.
- Tests: `panel.rs` `the_panel_links_a_recorded_text_to_its_recording` (en/fr/vi labels, href,
  target, rel, no nofollow, class equal to the read link's, after it),
  `the_first_section_opens_with_the_text` (replaces `:523-527`'s "2 folded"); `section.rs`
  `a_stored_choice_wins_over_the_default`, `a_section_open_by_default_renders_open`;
  `fragment/tests.rs` `a_recorded_text_links_to_audio_in_a_new_tab` (`/map/dn7`, `/dn7`,
  `/map/sim/sn12.72-81`, `/sim/sn12.72-81` linked; `/ds1.1`, `/map/ds1.1`, `/an1.17`,
  `/map/an1.17` without).
- Red: stubs (`None`, `false`) → each test. M1 `recording(..)` → always `Some`: `/ds1.1` fails.
  M2 `RwSignal::new(false)`: the two "open" tests. M3 `remembered_or`'s fallback `false`.

### S4 the card's click in a browser (Expected output 7)

- `tests/csr.rs` after `:422` (MN 10's panel): a window marker; a bubbling cancelable click
  (button 0) on `#host li > a[href="/map/dn22"]` returns `false`; `/map/dn22`, DN 22's panel,
  the `Texts visited` trail `MN 10` then `DN 22`, the marker kept; a ctrl-click on a card seen
  by a `document` listener (added then removed: the test counts listeners) as not prevented.
  `app/Cargo.toml:116-124` dev `web-sys` + `MouseEvent`, `MouseEventInit`.
- Red, in the browser with the scratchpad's chromedriver: M1 `text_ref.rs:246-247` removed →
  the trail assertion; M2 `text_ref.rs:216` → `true` → the ctrl-click assertion. Step 0 of the
  brief is the orchestrator's baseline of the existing browser test.

### Open

- QUESTION: Expected output 2 gives `/sim/ds1.1` as `Texts similar to Ds 1.1 Tikamātikā ·
  Suttas Map`, but `public/translations.json` has an English title for `ds1.1` ("Mātikā of
  Triplets"), so the design's rule gives `… Tikamātikā: Mātikā of Triplets · Suttas Map`.
  Recommended: the rule wins (the example was read from `graph-sim.json`, whose title is
  empty); S1 pins what the server renders and reports it.
- ASSUMPTION: DN 22 is a card of MN 10's panel in the SuttaCentral view under `/map` (028's
  probe used it; not read here). The wasm bundle's growth from the 32 KB list is measured at
  Verify. The script's `scripts` check (`028/checks.sh:61`) does not run the new Python test:
  the orchestrator adds it or S2 runs it by hand.

## As built

Four commits on the plan's `38bda49`, one per slice, each by a lane from one brief:

| Slice | Commit | What |
| --- | --- | --- |
| S1 | `77ee7f4` | `first.rs`: `text_title(locale, reference, view)`, `title_view(view, in_view, canonical)`; `live.rs`: the head memo's `in_view`; the three new keys and the two changed titles in three languages; `SAME_AS_ENGLISH` 15 |
| S2 | `23a5935` | `app/src/map/audio.rs` (`AUDIO_TEXT_URL`, `recording(uid)`), `audio_texts.txt` (4,167 uids), `scripts/audio_texts.py` with its test, the CI scripts job's line, the README's rows |
| S3 | `9cac8f7` | `panel.rs`: the second `ReadLink` (`panel_listen`), the first section `open_by_default`; `section.rs`: `remembered_or(read, default)` |
| S4 | `6cf34ac` | `app/tests/csr.rs`: the card's click and ctrl-click in a browser; dev `web-sys` + `MouseEvent`, `MouseEventInit` |

Departures from the design and the plan, each told to the user or settled here:

- `/ds1.1` and `/sim/ds1.1` are titled `Texts similar to Ds 1.1 Tikamātikā: Mātikā of Triplets ·
  Suttas Map`: the design's rule wins over its example (see Open; told to the user).
- S3's lane was stopped by the user after it had written the code and the tests; the
  orchestrator formatted, ran the checks and committed it. Its three mutations were not replayed.
- S4's wait is on the trail, not on the panel's text: MN 10's panel already shows
  "Mahāsatipaṭṭhāna" on DN 22's card, so the brief's wait passed before the panel changed.
- The panel's row wraps: "Listen to DN 7" sits on its own line under "Read on SuttaCentral"
  at the panel's width (shown to the user on the local build).

## Verify

On `6cf34ac`, the whole matrix (`scratchpad/028/checks.sh`, CI's commands under the isolated
toolchain): `exit 0` for fmt, leptosfmt, clippy (ssr, hydrate, csr wasm32, csr host, the map
crates host and wasm32), test (380 passed, 2 ignored; 368 before), test-csr (202, 2 ignored; 196
before), test-map (122, 1 ignored), doc (three), msrv, scripts, and the fragment's browser test
(1 passed). `deny: exit 1`, red on `main` before this task (a lockfile task, proposed).

Red seen first: S1 on stubs, then three mutations (the title's view ignored, the two keys
swapped, the memo passing the raw view); S2 on a stub, then two (the header lines counted, the
list not intersected with the map); S4 two in the browser (`the trail is MN 10 › DN 22: DN 22`;
`a ctrl-click is left to the browser, left: Some(true), right: Some(false)`). S3: its tests
written with the code, no mutation replayed.

The release build of `9cac8f7` (S4 changes no product code), served on 127.0.0.1:3329:

| Address | Status | Title | Audio link |
| --- | --- | --- | --- |
| `/` | 200 | `Suttas Map: the links between the suttas of the Pāli Canon` | none |
| `/dn7` | 200 | `Parallels of DN 7 Jāliyasutta: With Jāliya · Suttas Map` | `https://audio.palicanon.app/s/dn7` |
| `/sim/mn10` | 200 | `Texts similar to MN 10 Satipaṭṭhānasutta: Mindfulness Meditation · Suttas Map` | `…/s/mn10` |
| `/ds1.1` | 200 | `Texts similar to Ds 1.1 Tikamātikā: Mātikā of Triplets · Suttas Map` | none |
| `/an1.17` | 200 | `Parallels of AN 1.17 · Suttas Map` | none |
| `/zz999` | 404 | `Anattā · Suttas Map` | none |

One `aria-expanded="true"` on a text with neighbours; "Écouter DN 7" with the `lang=fr` cookie.
In a headless Chrome at 1280×900 (`/dn7`) and 390×844 (`/sim/mn10`): no console error, no
horizontal overflow; a click on the first neighbour's card changes the address, the title and the
audio link in the same document. The wasm bundle: 3,941,030 bytes (1,582,745 gzip), 40,354 more
than 028's build (14,721 gzip, 0.9 %).

The user looked at the local build and answered "aller" (2026-12-12) to "I finish the remaining
checks and merge locally".

## Review

One voice, sage on role-review (Studio `review`, seq 24 to 26), plus the orchestrator's read of
`live.rs`; rulings in seq 27. No code change.

- **`in_view` against the panel (given as high): refused as stated.** `index` is a memo of
  `graph` and `ready` needs `graph`; on a first load both read the server's opened text; the
  fix proposed reads a field `TextItem` does not have. **Accepted limit**: on a view change
  `view` moves at once and `data` keeps the earlier view's graph until the new one is installed,
  so for the time of that fetch the title names the new view while the panel shows the earlier
  one's neighbours, and a text only the earlier view has is titled "Parallels of" until the data
  lands. The server's render, which a crawler reads, is not concerned.
- **The card's browser test**: done after the review was asked (`6cf34ac`).
- **No browser test that the title follows a click, Back, a view change, a language switch**:
  true. Seen by hand (above); the server's titles are pinned. Follow-up proposed: the browser
  test keeps the head it is given and asserts its title after the card's click.
- **`encode_component(uid)`**: refused; it is what `read_href` does for the link beside it, and
  leaves a uid as it is.
- Hydration, the link's accessibility, the strings: hold.

## Retro

Digest by the orchestrator and one answer, sage on role-retro (Studio `retro`, seq 29 and 30).

Lessons (noted in Sippa, pending a person):

- A wait in a browser test names something only the new state shows. S4's brief waited on DN 22's
  title, which MN 10's panel already shows on a card: the wait passed at once and the first run
  was red on correct code.
- A wrapper around a check exits with the check's code. The S4 lane's own wrapper exited 0
  whatever cargo returned; the lane read the notification as green and applied a mutation before
  reading the exit line (reverted at once, no run under it).
- On work the user sees as small, give them a local address after the first slices that show
  something, and keep the remaining checks for after their look. The user: "on avance c'est un
  peu long pour juste le seo". What was cut then (S3's mutations not replayed, one review voice,
  the browser test after the user's look) broke nothing found so far.

Kept from the answer as proposals for the user, none done:

- The browser test keeps the head it is given and asserts its title after the card's click (the
  review's open point; today seen by hand only).
- Ask the review once every slice is in: it was asked while S4 was being built, and two of its
  six findings were "the browser test is missing".

Refused from the answer: a shared `wait_for_title_change` helper as a task of its own (one
assertion in the existing test covers it); a "CI-hardening" task for the lane's wrapper (it was a
scratch script of one lane, the orchestrator's check script prints each check's exit line).

Still open for the user: the push of local `main` (three commits ahead of `origin/main` before
this file's commit), the production tag, the lockfile task for `cargo deny`.

## Log

| Step | Result | Output |
| --- | --- | --- |
| Retro | 2026-12-12. Three lessons to Sippa, two proposals kept, two refused | `## Retro`; Studio `retro` seq 29, 30 |
| Merged | 2026-12-12. Squash on local `main`: `e92e563` (tree equal to the branch tip `c13a476`). Not pushed, not in prod | `git log main` |
| Review | 2026-12-12. sage (role-review) on the diff of S1 to S3; five points ruled, no code change, one accepted limit, one follow-up | `## Review`; Studio `review` seq 24 to 27 |
| Verify | 2026-12-12. The whole matrix on `6cf34ac` (`deny` red as on main); the release build read at six addresses and in a headless Chrome at two widths; the user's look at 127.0.0.1:3329, then "aller" | `## Verify` |
| Build | 2026-12-12. Four slices, four commits (`77ee7f4`, `23a5935`, `9cac8f7`, `6cf34ac`) | `## As built` |
| Plan | 2026-12-12. Four slices in order, one lane at a time, a brief each (`38bda49`) | `## Plan`; Studio `planner` seq 23 |
| Validation | 2026-12-12. The user: "contruit puis lien pour que je verifie". Q1 to Q5 as recommended, the four strings as tabled. Pointer of diagram #129 moved to v4. The user checks the built branch at a local address before any merge | this commit |
| Design | 2026-12-12. Diagram #129: v1 the area as it is, v4 the TARGET. Read by sage (role-design) and gemini (contract); every point answered in `design` (seq 20). Waiting for the user's validation | Studio `design` thread, seq 17 to 20 |
| Define | 2026-12-12. Grounded at c1561c4 by reading the files above; counts from the committed graphs and audio's live catalogue (Python, this session) | this file |
