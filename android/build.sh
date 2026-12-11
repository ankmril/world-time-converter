#!/bin/bash
# Builds the Android app: android/build/world-time.apk, signed and ready to install.
#
# The website itself has no build step. This script packs a copy of it (index.html, css/, js/) into an APK
# with the Android SDK's own tools, no Gradle: aapt2 for resources, javac and d8 for the one Java file,
# zipalign and apksigner to finish. The app's copy of index.html loads the bundled fonts (fonts/) instead of
# Google Fonts and adds bars.js.
#
# Needs a JDK (17 or later) and, in $ANDROID_HOME (default ~/Library/Android/sdk), build-tools;37.0.0 and
# platforms;android-36. On first run it makes a signing key in android/signing/ (kept out of git). Back that
# folder up: an update to an installed app must be signed with the same key.
set -euo pipefail
cd "$(dirname "$0")/.."
SDK=${ANDROID_HOME:-$HOME/Library/Android/sdk}
BT=$SDK/build-tools/37.0.0
JAR=$SDK/platforms/android-36/android.jar
OUT=android/build
for f in "$BT/aapt2" "$JAR"; do [ -e "$f" ] || { echo "Missing $f: install build-tools;37.0.0 and platforms;android-36" >&2; exit 1; }; done

VC=$(git rev-list --count HEAD 2>/dev/null || echo 1)  # version code: the commit count, so each build from a newer commit can update the last
VN="1.$VC"

rm -rf "$OUT" && mkdir -p "$OUT"/{www,classes,dex}

# 1. the site, with the app's changes to index.html
cp -R index.html css js "$OUT/www/"
mkdir "$OUT/www/fonts" && cp android/fonts/*.woff2 android/fonts/fonts.css "$OUT/www/fonts/" && cp android/bars.js "$OUT/www/"
sed -e '/rel="preconnect"/d' \
    -e 's#<link rel="stylesheet" href="https://fonts.googleapis.com[^>]*>#<link rel="stylesheet" href="fonts/fonts.css">#' \
    -e 's#</body>#<script src="bars.js"></script></body>#' index.html > "$OUT/www/index.html"
grep -q 'fonts/fonts.css' "$OUT/www/index.html" && grep -q 'bars.js' "$OUT/www/index.html" && ! grep -q 'googleapis' "$OUT/www/index.html" \
  || { echo "index.html changed shape: update the sed lines in android/build.sh" >&2; exit 1; }
mkdir -p "$OUT/assets" && mv "$OUT/www" "$OUT/assets/www"

# 2. resources and manifest
"$BT/aapt2" compile --dir android/res -o "$OUT/res.zip"
"$BT/aapt2" link -o "$OUT/unsigned.apk" -I "$JAR" --manifest android/AndroidManifest.xml -A "$OUT/assets" "$OUT/res.zip" \
  --min-sdk-version 26 --target-sdk-version 36 --version-code "$VC" --version-name "$VN"

# 3. code
javac -nowarn -Xlint:-options -XDsuppressNotes --release 17 -cp "$JAR" -d "$OUT/classes" $(find android/src -name '*.java')
"$BT/d8" --release --min-api 26 --lib "$JAR" --output "$OUT/dex" $(find "$OUT/classes" -name '*.class')
(cd "$OUT/dex" && zip -q -X ../unsigned.apk classes.dex)

# 4. align and sign
if [ ! -f android/signing/release.jks ]; then
  mkdir -p android/signing && (umask 077 && openssl rand -base64 24 > android/signing/password)
  keytool -genkeypair -keystore android/signing/release.jks -storetype PKCS12 -alias worldtime -keyalg RSA -keysize 3072 \
    -validity 10000 -dname "CN=World Time Converter" -storepass:file android/signing/password -keypass:file android/signing/password >/dev/null
  echo "Made a signing key in android/signing/. Back it up: updates must be signed with the same key."
fi
"$BT/zipalign" -f -p 4 "$OUT/unsigned.apk" "$OUT/aligned.apk"
"$BT/apksigner" -J-enable-native-access=ALL-UNNAMED sign --ks android/signing/release.jks --ks-key-alias worldtime --ks-pass file:android/signing/password \
  --out "$OUT/world-time.apk" "$OUT/aligned.apk"
"$BT/apksigner" -J-enable-native-access=ALL-UNNAMED verify "$OUT/world-time.apk"
rm -f "$OUT/unsigned.apk" "$OUT/aligned.apk" "$OUT/world-time.apk.idsig"
echo "Built $OUT/world-time.apk (version $VN, $(du -h "$OUT/world-time.apk" | cut -f1 | tr -d ' '))"
