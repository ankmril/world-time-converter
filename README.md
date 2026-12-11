# World Time Converter

Type a time and a place in plain words, such as `4am ist`, `noon tokyo tomorrow` or `9pm london to pst`, and one line chart shows that moment in every city on your list.

Use it at <https://ankmril.github.io/world-time-converter/>, or get the Android app: [world-time.apk](https://github.com/ankmril/world-time-converter/releases/latest/download/world-time.apk).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/world-time-dark.png">
  <img src="docs/world-time-light.png" alt="World Time Converter: the query 9am london to pst, with a line chart of that moment in seven cities from Pacific time to Sydney. London is highlighted and night hours are hatched.">
</picture>

The page looks like an old chart-recorder printout: ink on cream paper by day, the same printout on graphite by night. It's one HTML page with plain CSS and JavaScript, and the part that does the work (the place list, time zone maths and the reader for what you type) is written in Rust and compiled to WebAssembly. The compiled file is committed, so the site itself has no build step and no dependencies.

## What you can type

| Query | Shows |
|---|---|
| `4am ist`, `16:00 pst`, `3pm utc+5:30` | A time in a zone, by abbreviation or offset |
| `noon tokyo tomorrow`, `midnight sydney` | A time in a city, by name |
| `9am germany`, `7pm india` | A time in a country |
| `9pm london to pst` | A conversion; the target joins the chart |
| `10:30 new york to tokyo and london` | A conversion to several places |
| `15 mins to 7 est`, `half past 8 paris` | Spoken times |
| `friday 9am berlin`, `25 dec 10am nyc` | A weekday or a date |
| `in 3 hours`, `2 hours ago` | A time relative to now |
| `1733800000` | A Unix timestamp |

With the input empty, the chart shows the time right now and keeps it current. If a time could be morning or evening, an AM/PM switch appears under the input. If you type an abbreviation that isn't in use on that date (say `est` in July), a note explains how it was read.

## Using the chart

- **Shift the time:** drag the chart along its time axis, or focus it and use the arrow keys (15 minutes per press, or an hour with Shift or Page Up/Down). The input updates to match.
- **Night hours:** 10pm to 7am local time is hatched, so you can see at a glance who's asleep.
- **Midnight:** the firmer rule marks where the date changes.
- **Layout:** on laptops, tablets and TVs the cities run along the bottom and the time up the side; if they don't fit, scroll the chart sideways (a faded edge shows there's more). On phones the cities run down the side and the time across the top. The layout goes by the device, so resizing a window or turning a phone never changes it.
- **Highlights:** the place you typed is ringed and labelled. Your own zone appears as **You**, or is marked "you" if it's already on the list.

The title bar switches between a 12-hour and 24-hour clock, and between light and dark (it follows your system until you choose). **Edit cities** in the status bar adds or removes cities, countries or zones, up to 12.

Your city list, clock format and theme are saved in the browser's local storage, along with your last query for six hours. Nothing is sent anywhere. The only outside request is for the fonts, which load from Google Fonts.

### On a phone

Cities run down the side with the earliest at the bottom, so the line climbs to the top right as it does on a laptop. Drag the chart sideways to shift the time.

<p>
  <img src="docs/world-time-mobile-light.png" width="280" alt="The phone layout in the light theme: the query 9am london, with seven cities listed down the side, earliest at the bottom, and a line climbing to the top right. London is highlighted.">
  &nbsp;
  <img src="docs/world-time-mobile-dark.png" width="280" alt="The same phone layout in the dark theme.">
</p>

## Android app

`android/` turns the page into a small Android app for Android 8 or later. The app holds the same page and code, with the fonts packed in, so it works offline, and it has no internet permission. It follows the phone's dark mode, and the status and navigation bars take the page's colour.

**Download:** [world-time.apk](https://github.com/ankmril/world-time-converter/releases/latest/download/world-time.apk), from the [latest release](https://github.com/ankmril/world-time-converter/releases/latest). Open it on the phone to install it. Android asks once to allow installs from whichever app opened it, such as your browser or file manager. A newer release installs over the old one and keeps your cities and settings.

To build it yourself you need a JDK (17 or later) and two Android SDK packages, `build-tools;37.0.0` and `platforms;android-36`, in `$ANDROID_HOME` or `~/Library/Android/sdk`. Then run:

```bash
android/build.sh
```

That writes `android/build/world-time.apk`. Copy it to the phone and open it there to install it.

The first build makes a signing key in `android/signing/`, which git ignores. Keep a copy of that folder: an update to an installed app must be signed with the same key, or Android refuses it.

## Running it locally

The scripts are ES modules, and browsers won't load those from a `file://` page, so serve the folder over HTTP:

```bash
python3 -m http.server 8000
```

Then open <http://localhost:8000>. Any static host, such as GitHub Pages, works the same way.

It needs a current browser: Chrome or Edge 123+, Firefox 120+, or Safari 17.5+.

## The Rust core

`core/` is a Rust library that compiles to `js/core.wasm`. It holds the place list, the time zone maths, the query reader and the clock and date wording. `js/core.js` loads it and hands its functions to the rest of the page. The core asks the browser for time zone offsets (through `Intl`), so time zone rules still come from the browser's own up-to-date data.

After changing anything in `core/`, rebuild the WebAssembly file and commit it with your change:

```bash
core/build.sh
```

That runs the core's tests, then writes `js/core.wasm`. It needs [Rust](https://rustup.rs) and its WebAssembly target (`rustup target add wasm32-unknown-unknown`). The core has one dependency, [`regex-lite`](https://crates.io/crates/regex-lite).

## Project layout

```
index.html        the page's markup
css/styles.css    all styles; the design notes are at the top, and each colour is a light/dark pair
js/
  app.js          entry point: state, readout, controls, saved settings
  chart.js        draws the SVG chart and handles dragging and arrow keys
  core.js         loads core.wasm and exports its functions to the two files above
  core.wasm       the Rust core, compiled (built by core/build.sh)
core/             the Rust core: places, time zone maths, the query reader, clock and date wording
  src/data.rs     reference tables: places, aliases, zone abbreviations
docs/             screenshots for this README (laptop and phone, light and dark)
android/          the Android app: build.sh packs the page into an APK, with the fonts in fonts/
```

To add a place or an alias, edit `DATA` in `core/src/data.rs` (the format is in the comment above it), then run `core/build.sh`.
