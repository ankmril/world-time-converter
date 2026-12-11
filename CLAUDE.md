# World Time Converter

A one-page world time converter: type a time and place ("4am ist", "noon tokyo tomorrow", "9pm london to pst") and a line chart shows that moment in each city on the list. Plain HTML, CSS and native ES modules for the page, and a Rust core (place data, time zone maths, the query parser, clock and date wording) compiled to WebAssembly. The compiled `js/core.wasm` is committed, so the website has no build step, no JS dependencies and no package.json. Keep it that way. The Android app in `android/` is a wrapper with its own build script and no Gradle.

## Running it

The scripts are ES modules, and Chrome and Firefox won't load module scripts from a `file://` page, so serve the folder over HTTP instead of opening `index.html` directly:

```bash
python3 -m http.server 8000
```

Then open http://localhost:8000. Any static host works the same way.

After any change under `core/`, run `core/build.sh`: it runs `cargo test`, builds the wasm32-unknown-unknown release and copies it to `js/core.wasm`. Commit the new `js/core.wasm` with the Rust change. Rust lives in `~/.cargo` with the `wasm32-unknown-unknown` target installed.

## File layout

```
index.html       markup only; links css/styles.css and loads js/app.js as a module
README.md        the GitHub front page; its screenshots live in docs/ (when one changes, save it under a new
                 file name: GitHub and browsers cache README images by URL, so a replaced file can keep showing)
css/
  styles.css     all styles; the design brief is the comment at the top, and each colour is one
                 light-dark(day, night) pair in :root
js/
  core.js        the bridge to core.wasm: loads it (top-level await), supplies what only the browser knows (Intl
                 offsets, which zone ids exist, accent folding) and exports the core's functions and tables under
                 their old JS names: MON, WD, WDL, DEFAULTS, BYNAME, LOCAL, wall, toInstant, stdOff, isDST, abbrFor,
                 fmtOff, offToken, fixedPlace, keyOf, canon, tzOK, pad, timeParts, timeStr, dateStr, durStr, parse,
                 setMer, resolvePlace
  core.wasm      the compiled Rust core (built by core/build.sh, committed)
  chart.js       the SVG line chart: createChart draws it, redraws on resize, and turns drags and arrow keys into
                 a new time; also exports esc, the HTML escaper. Layout is fixed per device (DOWN): phones (screen
                 short side under 600px) get cities down the side, earliest at the bottom so the line still climbs to the top right, everything else cities across, scrolling
                 sideways if they don't fit. It never depends on the window, so it never flips
  app.js         entry point: holds the state, writes the readout, wires up the controls (including the theme toggle), saves to localStorage
core/            the Rust core (crate worldtime-core; one dependency, regex-lite); build.sh builds it into js/core.wasm
  src/lib.rs     the WebAssembly boundary: wt_* exports. Text goes in as (pointer, length) from wt_alloc; text results
                 are read from wt_out(); numbers from wall() from wt_nums(); structured results are JSON
  src/data.rs    reference tables, no logic: the place list (DATA), DEFAULTS, zone abbreviations (ABBR), zone id aliases
                 (CANON), Intl city names to skip (SKIP), month and weekday names
  src/host.rs    the imports from core.js (offset, tz_ok, fold), with native stand-ins so cargo test runs off the browser
  src/time.rs    JavaScript's date arithmetic (Date.UTC, UTC fields) and number formatting, reproduced exactly
  src/zone.rs    time zone maths on a place: offset, wall-clock time, daylight saving, instant for a wall-clock time,
                 abbreviation, offsets written out, keyOf
  src/text.rs    the clock, date and duration strings
  src/index.rs   the name index built from DATA and the browser's zone ids, plus LOCAL and UTC
  src/parse.rs   reads typed text: parse, set_mer, resolve_place
  src/json.rs    the little JSON writer for results
android/         the Android app: a full-screen WebView showing the site, for Android 8+, no internet permission
  build.sh       builds android/build/world-time.apk with the SDK tools directly (aapt2, javac, d8, apksigner). It copies
                 index.html, css/ and js/ (core.wasm included) into the APK, and in the app's copy of index.html swaps the Google Fonts link for
                 the bundled fonts/fonts.css and adds bars.js; if that head changes, update its sed lines
  src/.../Main.java  the one activity: serves the bundled files from https://appassets.androidplatform.net/, keeps the page
                 clear of the system bars and keyboard, and colours the bars to match the page
  bars.js        app-only script: reports the page background colour to the app whenever the theme changes
  fonts/         IBM Plex Mono (400, 500, 600) and VT323, Latin and Latin Extended subsets, with their OFL licences;
                 if styles.css starts using another weight, add it here
  res/           launcher icon (the chart in miniature) and the theme that colours the window while the page loads
  build/, signing/  build output and the signing key; both are gitignored, and the key must be kept to sign updates
```

Imports run one way, with no cycles: `core.js` ← `chart.js` ← `app.js` (app.js also imports core.js directly). Each module lists its exports in an `export {…}` line at the bottom.

The core was ported from JavaScript and is meant to answer exactly as that code did: Date.UTC's quirks, JS number formatting, UTF-16 lengths for ordering names, JS's `\s`, and regex lookaheads (which regex-lite lacks) done by hand in `replace_where`. Keep that when changing it. One deliberate difference: an instant outside JS's date range (±8.64e15 ms) reads as nothing understood (`ok:false`) where the old code threw.

## How the pieces fit

- `app.js` owns all mutable state: the parsed query (`state`), the parse error (`err`), the city list (`cities`) and the clock format (`fmt`, `'12'` or `'24'`). No module imports from `app.js`.
- `chart.js` reads that state through the `view()` callback passed to `createChart`, and reports drags and key presses by calling `setInstant(t)`. Its drag state stays inside the chart; `chart.dragging()` tells the app whether a drag is under way.
- Other modules get `fmt` as an argument (`timeParts`, `timeStr`) or through `view()`; none keeps its own copy.
- A place is `{name,tz,lat,lon}` for an IANA zone or `{name,fixed,lat,lon}` for a fixed offset in minutes; `LOCAL` also has `local:true`. Places come out of the core as fresh objects (parsed JSON), so match them with `keyOf()` or the `local` flag, never by identity.
- core.js passes a place to the core as a zone: a fixed offset in minutes, or NaN and the IANA id.
- localStorage keys: `wt.cities` (the city list), `wt.fmt` (the clock format), `wt.theme` (`dark` or `light`; unset follows the system) and `wt.q` (the last query, restored if under six hours old).

## Conventions

- The JS is written in a compact style (short names, one-line functions, few spaces). Match it. The Rust is plainer but still terse: short helpers, one-line bodies where they fit, a doc comment on each module and on anything not obvious.
- To add a place or alias, edit `DATA` in `core/src/data.rs` (the format is in the comment above it), then run `core/build.sh`.
- The core has unit tests (`cargo test` in core/, run by core/build.sh); the page has no tests or linter. Check changes in a browser, served over HTTP, with the console open. For the Android app, rebuild with `android/build.sh`, install with `adb install -r android/build/world-time.apk` and check it on an emulator or phone. To publish it, commit and push first (the version is the commit count), rebuild, then `gh release create v1.<count> android/build/world-time.apk`: the README links to `releases/latest/download/world-time.apk`, so keep that file name.
