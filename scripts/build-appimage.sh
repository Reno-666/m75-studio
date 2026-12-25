#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APPDIR="$ROOT_DIR/AppDir"
DIST="$ROOT_DIR/dist"
BIN="$ROOT_DIR/target/release/m75-studio"

if [ ! -x "$BIN" ] || [ "${1:-}" = "--rebuild" ]; then
  echo "[AppImage] Đang biên dịch m75-studio bản release..."
  (cd "$ROOT_DIR" && cargo build --release)
fi

rm -rf "$APPDIR"
mkdir -p \
  "$APPDIR/usr/bin" \
  "$APPDIR/usr/share/applications" \
  "$APPDIR/usr/share/icons/hicolor/scalable/apps" \
  "$APPDIR/usr/share/icons/hicolor/256x256/apps" \
  "$APPDIR/usr/share/m75-studio" \
  "$DIST"

cp "$BIN" "$APPDIR/usr/bin/m75-studio"
chmod +x "$APPDIR/usr/bin/m75-studio"

cp "$ROOT_DIR/packaging/m75-studio.desktop" "$APPDIR/m75-studio.desktop"
cp "$ROOT_DIR/packaging/m75-studio.desktop" "$APPDIR/usr/share/applications/m75-studio.desktop"
cp "$ROOT_DIR/web/icon.svg" "$APPDIR/m75-studio.svg"
cp "$ROOT_DIR/web/icon.svg" "$APPDIR/usr/share/icons/hicolor/scalable/apps/m75-studio.svg"
cp "$ROOT_DIR/packaging/99-xinmeng-m75.rules" "$APPDIR/usr/share/m75-studio/"
cp "$ROOT_DIR/packaging/install-udev.sh" "$APPDIR/usr/share/m75-studio/"
chmod +x "$APPDIR/usr/share/m75-studio/install-udev.sh"

# Tạo icon PNG 256x256 cho .DirIcon và các môi trường desktop không hỗ trợ SVG trong AppImage
python3 - "$APPDIR/m75-studio.png" <<'PY'
import sys, struct, zlib
out = sys.argv[1]
try:
    from PIL import Image, ImageDraw
    img = Image.new("RGBA", (256, 256), (15, 15, 35, 255))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([12, 12, 244, 244], radius=52, fill=(24, 22, 48, 255), outline=(124, 58, 237, 255), width=8)
    d.rounded_rectangle([36, 70, 220, 186], radius=22, fill=(16, 15, 34, 255), outline=(6, 182, 212, 255), width=5)
    cols = [(124,58,237,255), (167,139,250,255), (6,182,212,255), (244,63,94,255)]
    for i, c in enumerate(cols):
        x = 50 + i * 32
        d.rounded_rectangle([x, 88, x + 24, 110], radius=5, fill=c)
    d.ellipse([184, 86, 210, 112], fill=(226, 232, 240, 255), outline=(124, 58, 237, 255), width=4)
    for i in range(4):
        x = 50 + i * 35
        d.rounded_rectangle([x, 120, x + 26, 138], radius=5, fill=(45, 42, 78, 255))
    d.rounded_rectangle([72, 150, 184, 168], radius=6, fill=(124, 58, 237, 255))
    img.save(out)
except ImportError:
    w = h = 256
    rows = []
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            r, g, b, a = 15, 15, 35, 255
            if 12 <= x <= 244 and 12 <= y <= 244:
                r, g, b = 24, 22, 48
            if (12 <= x <= 20 or 236 <= x <= 244 or 12 <= y <= 20 or 236 <= y <= 244) and 12 <= x <= 244 and 12 <= y <= 244:
                r, g, b = 124, 58, 237
            if 36 <= x <= 220 and 70 <= y <= 186:
                r, g, b = 16, 15, 34
                if x <= 41 or x >= 215 or y <= 75 or y >= 181:
                    r, g, b = 6, 182, 212
                elif 88 <= y <= 110 and 50 <= x <= 174 and (x - 50) % 32 < 24:
                    cols = [(124,58,237),(167,139,250),(6,182,212),(244,63,94)]
                    r, g, b = cols[min(3, (x - 50) // 32)]
                elif 86 <= y <= 112 and 184 <= x <= 210:
                    r, g, b = 226, 232, 240
                elif 120 <= y <= 138 and 50 <= x <= 186 and (x - 50) % 35 < 26:
                    r, g, b = 45, 42, 78
                elif 150 <= y <= 168 and 72 <= x <= 184:
                    r, g, b = 124, 58, 237
            row.extend((r, g, b, a))
        rows.append(bytes(row))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    with open(out, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b""))
PY
cp "$APPDIR/m75-studio.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/m75-studio.png"
ln -sf m75-studio.png "$APPDIR/.DirIcon"

cat > "$APPDIR/AppRun" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
HERE="$(dirname "$(readlink -f "$0")")"
if [ "${1:-}" = "--install-udev" ]; then
  exec "$HERE/usr/share/m75-studio/install-udev.sh"
fi
exec "$HERE/usr/bin/m75-studio" "$@"
EOF
chmod +x "$APPDIR/AppRun"

if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate "$APPDIR/m75-studio.desktop"
fi

APPIMAGETOOL="${APPIMAGETOOL:-$(command -v appimagetool || true)}"
if [ -z "$APPIMAGETOOL" ]; then
  echo "[AppImage] Không tìm thấy appimagetool trong PATH. Đã dựng sẵn thư mục AppDir tại $APPDIR." >&2
  echo "[AppImage] Tải appimagetool rồi chạy: ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 ./appimagetool-x86_64.AppImage \"$APPDIR\" \"$DIST/M75-Studio-x86_64.AppImage\"" >&2
  exit 1
fi

OUT_APPIMAGE="$DIST/M75-Studio-x86_64.AppImage"
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$APPIMAGETOOL" --no-appstream "$APPDIR" "$OUT_APPIMAGE"
chmod +x "$OUT_APPIMAGE"
ls -lh "$OUT_APPIMAGE"
