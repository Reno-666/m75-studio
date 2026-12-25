#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SDK="${ANDROID_HOME:-$HOME/Android/Sdk}"
BT="$SDK/build-tools/34.0.0"
PLATFORM="$SDK/platforms/android-35/android.jar"

if [ ! -d "$BT" ]; then
  BT="$(find "$SDK/build-tools" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -n1)"
fi
if [ ! -f "$PLATFORM" ]; then
  PLATFORM="$(find "$SDK/platforms" -name android.jar | sort -V | tail -n1)"
fi

BUILD="$ROOT_DIR/android/build"
DIST="$ROOT_DIR/dist"
rm -rf "$BUILD"
mkdir -p "$BUILD/gen" "$BUILD/obj" "$BUILD/dex" "$BUILD/res_compiled" "$ROOT_DIR/android/assets/www" "$ROOT_DIR/android/res/mipmap-xxxhdpi" "$DIST"

# 1. Đồng bộ toàn bộ giao diện Pro-Max vào assets/www
cp "$ROOT_DIR/web/index.html" "$ROOT_DIR/web/style.css" "$ROOT_DIR/web/app.js" "$ROOT_DIR/web/manifest.json" "$ROOT_DIR/web/icon.svg" "$ROOT_DIR/android/assets/www/"

# 2. Sinh icon PNG 192x192 cho launcher Android (ưu tiên PIL, fallback pure-Python PNG không cần gói ngoài)
python3 - "$ROOT_DIR/android/res/mipmap-xxxhdpi/ic_launcher.png" <<'PY'
import sys, struct, zlib
out = sys.argv[1]
try:
    from PIL import Image, ImageDraw
    img = Image.new("RGBA", (192, 192), (15, 15, 35, 255))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([8, 8, 184, 184], radius=40, fill=(24, 22, 48, 255), outline=(124, 58, 237, 255), width=6)
    d.rounded_rectangle([26, 52, 166, 140], radius=16, fill=(16, 15, 34, 255), outline=(6, 182, 212, 255), width=4)
    colors = [(124,58,237,255), (167,139,250,255), (6,182,212,255), (244,63,94,255)]
    for i, col in enumerate(colors):
        x = 38 + i * 24
        d.rounded_rectangle([x, 66, x + 18, 82], radius=4, fill=col)
    d.ellipse([138, 64, 158, 84], fill=(226, 232, 240, 255), outline=(124, 58, 237, 255), width=3)
    for i in range(4):
        x = 38 + i * 26
        d.rounded_rectangle([x, 90, x + 20, 104], radius=4, fill=(45, 42, 78, 255))
    d.rounded_rectangle([54, 112, 138, 126], radius=5, fill=(124, 58, 237, 255))
    img.save(out)
except ImportError:
    w = h = 192
    rows = []
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            r, g, b, a = 15, 15, 35, 255
            if 10 <= x <= 182 and 10 <= y <= 182:
                r, g, b = 24, 22, 48
            if (10 <= x <= 16 or 176 <= x <= 182 or 10 <= y <= 16 or 176 <= y <= 182) and 10 <= x <= 182 and 10 <= y <= 182:
                r, g, b = 124, 58, 237
            if 28 <= x <= 164 and 54 <= y <= 138:
                r, g, b = 16, 15, 34
                if x <= 32 or x >= 160 or y <= 58 or y >= 134:
                    r, g, b = 6, 182, 212
                elif 66 <= y <= 82 and 38 <= x <= 130 and (x - 38) % 24 < 18:
                    cols = [(124,58,237),(167,139,250),(6,182,212),(244,63,94)]
                    r, g, b = cols[min(3, (x - 38) // 24)]
                elif 64 <= y <= 84 and 138 <= x <= 158:
                    r, g, b = 226, 232, 240
                elif 90 <= y <= 104 and 38 <= x <= 140 and (x - 38) % 26 < 20:
                    r, g, b = 45, 42, 78
                elif 112 <= y <= 126 and 54 <= x <= 138:
                    r, g, b = 124, 58, 237
            row.extend((r, g, b, a))
        rows.append(bytes(row))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    with open(out, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b""))
PY

# 3. Biên dịch tài nguyên & liên kết APK thô bằng aapt2
"$BT/aapt2" compile --dir "$ROOT_DIR/android/res" -o "$BUILD/res_compiled/res.zip"
"$BT/aapt2" link \
  -I "$PLATFORM" \
  --manifest "$ROOT_DIR/android/AndroidManifest.xml" \
  -A "$ROOT_DIR/android/assets" \
  --java "$BUILD/gen" \
  -o "$BUILD/unaligned.apk" \
  "$BUILD/res_compiled/res.zip"

# 4. Biên dịch Java -> classes -> DEX (d8)
javac --release 11 -classpath "$PLATFORM" -d "$BUILD/obj" \
  "$BUILD/gen/com/xinmeng/m75studio/R.java" \
  "$ROOT_DIR/android/src/com/xinmeng/m75studio/MainActivity.java" \
  "$ROOT_DIR/android/src/com/xinmeng/m75studio/M75HidAndroid.java"

find "$BUILD/obj" -name "*.class" > "$BUILD/classes.list"
"$BT/d8" --lib "$PLATFORM" --min-api 26 --output "$BUILD/dex" @"$BUILD/classes.list"

# 5. Đưa classes.dex vào APK bằng Python zipfile (không phụ thuộc lệnh zip), zipalign & ký keystore
python3 - "$BUILD/unaligned.apk" "$BUILD/dex/classes.dex" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1], "a", compression=zipfile.ZIP_DEFLATED) as zf:
    zf.write(sys.argv[2], "classes.dex")
PY
"$BT/zipalign" -f -p 4 "$BUILD/unaligned.apk" "$BUILD/aligned.apk"

KEYSTORE="$ROOT_DIR/android/debug.keystore"
if [ ! -f "$KEYSTORE" ]; then
  keytool -genkeypair -v -keystore "$KEYSTORE" -storepass android -alias m75studio -keypass android \
    -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=M75 Studio,O=XINMENG Community,C=VN" >/dev/null 2>&1
fi

OUT_APK="$DIST/M75-Studio-Android.apk"
"$BT/apksigner" sign --ks "$KEYSTORE" --ks-pass pass:android --key-pass pass:android --out "$OUT_APK" "$BUILD/aligned.apk"
"$BT/apksigner" verify "$OUT_APK"
ls -lh "$OUT_APK"
