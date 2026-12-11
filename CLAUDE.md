# World Time Converter

A one-page world time converter: type a time and place ("4am ist", "noon tokyo tomorrow", "9pm london to pst") and a line chart shows that moment in each city on the list. Plain HTML, CSS and native ES modules: no build step, no dependencies, no package.json. Keep it that way. The Android app in `android/` is a wrapper with its own build script and no Gradle; the website itself still has no build step.

## Running it

The scripts are ES modules, and Chrome and Firefox won't load module scripts from a `file://` page, so serve the folder over HTTP instead of opening `index.html` directly:

```bash
python3 -m http.server 8000
```

Then open http://localhost:8000. Any static host works the same way.

## File layout

```
index.html       markup only; links css/styles.css and loads js/app.js as a module
README.md        the GitHub front page; its screenshots live in docs/ (when one changes, save it under a new
                 file name: GitHub and browsers cache README images by URL, so a replaced file can keep showing)
css/
  styles.css     all styles; the design brief is the comment at the top, and each colour is one
                 light-dark(day, night) pair in :root
js/
  data.js        reference tables, no logic: the place list (DATA), DEFAULTS, zone abbreviations (ABBR),
                 zone id aliases (CANON), Intl city names to skip (SKIP), month and weekday names
  timezone.js    time zone maths on a place: offset, wall-clock time, daylight saving, the instant for a
                 wall-clock time, abbreviation; plus the clock and date strings (timeParts, timeStr, dateStr, durStr)
  parser.js      builds the name index from DATA and Intl's zone ids, and reads typed text: parse, setMer,
                 resolvePlace; also exports BYNAME (places by name) and LOCAL (the viewer's own zone)
  chart.js       the SVG line chart: createChart draws it, redraws on resize, and turns drags and arrow keys into
                 a new time; also exports esc, the HTML escaper. Layout is fixed per device (DOWN): phones (screen
                 short side under 600px) get cities down the side, earliest at the bottom so the line still climbs to the top right, everything else cities across, scrolling
                 sideways if they don't fit. It never depends on the window, so it never flips
  app.js         entry point: holds the state, writes the readout, wires up the controls (including the theme toggle), saves to localStorage
android/         the Android app: a full-screen WebView showing the site, for Android 8+, no internet permission
  build.sh       builds android/build/world-time.apk with the SDK tools directly (aapt2, javac, d8, apksigner). It copies
                 index.html, css/ and js/ into the APK, and in the app's copy of index.html swaps the Google Fonts link for
                 the bundled fonts/fonts.css and adds bars.js; if that head changes, update its sed lines
  src/.../Main.java  the one activity: serves the bundled files from https://appassets.androidplatform.net/, keeps the page
                 clear of the system bars and keyboard, and colours the bars to match the page
  bars.js        app-only script: reports the page background colour to the app whenever the theme changes
  fonts/         IBM Plex Mono (400, 500, 600) and VT323, Latin and Latin Extended subsets, with their OFL licences;
                 if styles.css starts using another weight, add it here
  res/           launcher icon (the chart in miniature) and the theme that colours the window while the page loads
  build/, signing/  build output and the signing key; both are gitignored, and the key must be kept to sign updates
```

Imports run one way, with no cycles: `data.js` ← `timezone.js` ← `parser.js` ← `chart.js` ← `app.js` (app.js also imports the first three directly). Each module lists its exports in an `export {…}` line at the bottom.

## How the pieces fit

- `app.js` owns all mutable state: the parsed query (`state`), the parse error (`err`), the city list (`cities`) and the clock format (`fmt`, `'12'` or `'24'`). No module imports from `app.js`.
- `chart.js` reads that state through the `view()` callback passed to `createChart`, and reports drags and key presses by calling `setInstant(t)`. Its drag state stays inside the chart; `chart.dragging()` tells the app whether a drag is under way.
- Other modules get `fmt` as an argument (`timeParts`, `timeStr`) or through `view()`; none keeps its own copy.
- A place is `{name,tz,lat,lon}` for an IANA zone or `{name,fixed,lat,lon}` for a fixed offset in minutes; `LOCAL` also has `local:true`. Places are matched with `keyOf()`, not by identity.
- localStorage keys: `wt.cities` (the city list), `wt.fmt` (the clock format), `wt.theme` (`dark` or `light`; unset follows the system) and `wt.q` (the last query, restored if under six hours old).

## Conventions

- The code is written in a compact style (short names, one-line functions, few spaces). Match it.
- To add a place or alias, edit `DATA` in `js/data.js`; the format is in the comment above it.
- There are no tests or linter. Check changes in a browser, served over HTTP, with the console open. For the Android app, rebuild with `android/build.sh`, install with `adb install -r android/build/world-time.apk` and check it on an emulator or phone.
