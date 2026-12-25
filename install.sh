#!/usr/bin/env bash
set -euo pipefail

# M75 Studio — Trình cài đặt 1 dòng lệnh cho Linux
# Dùng: curl -fsSL https://raw.githubusercontent.com/Reno-666/m75-studio/main/install.sh | bash

REPO="Reno-666/m75-studio"
INSTALL_DIR="$HOME/.local/share/m75-studio"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_SVG_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"
ICON_PNG_DIR="$HOME/.local/share/icons/hicolor/256x256/apps"
PIXMAP_DIR="$HOME/.local/share/pixmaps"
APPIMAGE_PATH="$INSTALL_DIR/M75-Studio-x86_64.AppImage"
LAUNCHER_PATH="$BIN_DIR/m75-studio"
DESKTOP_PATH="$APP_DIR/m75-studio.desktop"
ICON_SVG_PATH="$ICON_SVG_DIR/m75-studio.svg"
ICON_PNG_PATH="$INSTALL_DIR/m75-studio.png"
OLD_UDEV_DST="/etc/udev/rules.d/99-xinmeng-m75.rules"
UDEV_DST="/etc/udev/rules.d/70-xinmeng-m75.rules"

NO_UDEV=0
FROM_SOURCE=0
UNINSTALL=0

for arg in "$@"; do
  case "$arg" in
    --no-udev) NO_UDEV=1 ;;
    --from-source) FROM_SOURCE=1 ;;
    --uninstall) UNINSTALL=1 ;;
    -h|--help)
      echo "M75 Studio Installer (Linux)"
      echo "  --no-udev      Bỏ qua bước cài đặt udev rules"
      echo "  --from-source  Biên dịch trực tiếp từ mã nguồn bằng cargo"
      echo "  --uninstall    Gỡ bỏ hoàn toàn M75 Studio khỏi hệ thống"
      exit 0
      ;;
  esac
done

c_violet='\033[1;35m'
c_cyan='\033[1;36m'
c_green='\033[1;32m'
c_yellow='\033[1;33m'
c_reset='\033[0m'

info()  { printf "${c_cyan}[M75 Studio]${c_reset} %s\n" "$1"; }
ok()    { printf "${c_green}[✓]${c_reset} %s\n" "$1"; }
warn()  { printf "${c_yellow}[!]${c_reset} %s\n" "$1"; }

refresh_desktop_caches() {
  command -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
  command -v kbuildsycoca6 >/dev/null 2>&1 && kbuildsycoca6 --noincremental >/dev/null 2>&1 || true
  command -v kbuildsycoca5 >/dev/null 2>&1 && kbuildsycoca5 --noincremental >/dev/null 2>&1 || true
}

if [ "$UNINSTALL" -eq 1 ]; then
  info "Đang gỡ bỏ M75 Studio..."
  rm -rf "$INSTALL_DIR" "$LAUNCHER_PATH" "$DESKTOP_PATH" "$ICON_SVG_PATH" \
    "$ICON_PNG_DIR/m75-studio.png" "$PIXMAP_DIR/m75-studio.png"
  if [ -f "$UDEV_DST" ] || [ -f "$OLD_UDEV_DST" ]; then
    warn "Để xóa udev rule, chạy: sudo rm -f $UDEV_DST $OLD_UDEV_DST && sudo udevadm control --reload-rules"
  fi
  refresh_desktop_caches
  ok "Đã gỡ bỏ M75 Studio thành công."
  exit 0
fi

printf "\n${c_violet}╔════════════════════════════════════════════════════════╗${c_reset}\n"
printf "${c_violet}║   M75 STUDIO — XINMENG M75 Pro Configurator (Linux)    ║${c_reset}\n"
printf "${c_violet}╚════════════════════════════════════════════════════════╝${c_reset}\n\n"

mkdir -p "$INSTALL_DIR" "$BIN_DIR" "$APP_DIR" "$ICON_SVG_DIR" "$ICON_PNG_DIR" "$PIXMAP_DIR"

ARCH="$(uname -m)"
INSTALLED_MODE=""

if [ "$FROM_SOURCE" -eq 0 ] && [ "$ARCH" = "x86_64" ]; then
  URL="https://github.com/$REPO/releases/latest/download/M75-Studio-x86_64.AppImage"
  info "Đang tải M75-Studio-x86_64.AppImage mới nhất từ GitHub Releases..."
  if curl -fL --progress-bar "$URL" -o "$APPIMAGE_PATH.tmp"; then
    mv "$APPIMAGE_PATH.tmp" "$APPIMAGE_PATH"
    chmod +x "$APPIMAGE_PATH"
    INSTALLED_MODE="appimage"
    ok "Đã tải AppImage tại $APPIMAGE_PATH"
  else
    rm -f "$APPIMAGE_PATH.tmp"
    warn "Không tải được AppImage từ Release, chuyển sang biên dịch từ mã nguồn..."
  fi
fi

if [ -z "$INSTALLED_MODE" ]; then
  if ! command -v cargo >/dev/null 2>&1 || ! command -v git >/dev/null 2>&1; then
    echo "Lỗi: Không tải được AppImage và máy chưa cài cargo/git để biên dịch từ mã nguồn." >&2
    echo "Cài Rust tại https://rustup.rs hoặc tải AppImage thủ công từ https://github.com/$REPO/releases" >&2
    exit 1
  fi
  TMP_SRC="$(mktemp -d)"
  trap 'rm -rf "$TMP_SRC"' EXIT
  info "Đang clone mã nguồn và biên dịch bản release (0 external crates)..."
  git clone --depth 1 "https://github.com/$REPO.git" "$TMP_SRC/m75-studio"
  (cd "$TMP_SRC/m75-studio" && cargo build --release)
  cp "$TMP_SRC/m75-studio/target/release/m75-studio" "$INSTALL_DIR/m75-studio-bin"
  chmod +x "$INSTALL_DIR/m75-studio-bin"
  INSTALLED_MODE="binary"
  ok "Đã biên dịch thành công binary gốc tại $INSTALL_DIR/m75-studio-bin"
fi

# Wrapper khởi chạy thông minh (tự bật APPIMAGE_EXTRACT_AND_RUN=1 khi distro mới thiếu libfuse2)
if [ "$INSTALLED_MODE" = "appimage" ]; then
  cat > "$LAUNCHER_PATH" <<EOF
#!/usr/bin/env bash
set -euo pipefail
APPIMAGE="$APPIMAGE_PATH"
if ! ldconfig -p 2>/dev/null | grep -q "libfuse.so.2"; then
  export APPIMAGE_EXTRACT_AND_RUN=1
fi
exec "\$APPIMAGE" "\$@"
EOF
else
  cat > "$LAUNCHER_PATH" <<EOF
#!/usr/bin/env bash
exec "$INSTALL_DIR/m75-studio-bin" "\$@"
EOF
fi
chmod +x "$LAUNCHER_PATH"

# Tạo bộ icon đầy đủ (SVG + PNG 256x256 cho KDE Plasma / GNOME / Taskbar / Menu)
cat > "$ICON_SVG_PATH" <<'EOF'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1A1738"/>
      <stop offset="100%" stop-color="#0F0F23"/>
    </linearGradient>
    <linearGradient id="accent" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#E600FF"/>
      <stop offset="52%" stop-color="#06B6D4"/>
      <stop offset="100%" stop-color="#FF0033"/>
    </linearGradient>
  </defs>
  <rect x="6" y="6" width="116" height="116" rx="28" fill="url(#bg)" stroke="url(#accent)" stroke-width="5"/>
  <rect x="20" y="36" width="88" height="56" rx="12" fill="#131229" stroke="#3B356E" stroke-width="2.5"/>
  <rect x="28" y="45" width="12" height="10" rx="3" fill="#E600FF"/>
  <rect x="44" y="45" width="12" height="10" rx="3" fill="#A78BFA"/>
  <rect x="60" y="45" width="12" height="10" rx="3" fill="#06B6D4"/>
  <rect x="76" y="45" width="12" height="10" rx="3" fill="#FF0033"/>
  <circle cx="96" cy="50" r="6" fill="#E2E8F0" stroke="#E600FF" stroke-width="2"/>
  <rect x="28" y="60" width="14" height="10" rx="3" fill="#2A274A"/>
  <rect x="46" y="60" width="14" height="10" rx="3" fill="#2A274A"/>
  <rect x="64" y="60" width="14" height="10" rx="3" fill="#2A274A"/>
  <rect x="82" y="60" width="18" height="10" rx="3" fill="#2A274A"/>
  <rect x="38" y="75" width="52" height="9" rx="3" fill="url(#accent)"/>
</svg>
EOF

DESKTOP_ICON="$ICON_SVG_PATH"
if command -v python3 >/dev/null 2>&1; then
  python3 - "$ICON_PNG_PATH" <<'PY' && DESKTOP_ICON="$ICON_PNG_PATH" || true
import sys, struct, zlib
out = sys.argv[1]
try:
    from PIL import Image, ImageDraw
    img = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([10, 10, 246, 246], radius=56, fill=(22, 19, 46, 255), outline=(220, 38, 255, 255), width=10)
    d.rounded_rectangle([34, 68, 222, 188], radius=24, fill=(14, 13, 32, 255), outline=(6, 182, 212, 255), width=6)
    # 2 dải LED hông trái/phải
    d.rounded_rectangle([20, 84, 28, 172], radius=4, fill=(230, 0, 255, 255))
    d.rounded_rectangle([228, 84, 236, 172], radius=4, fill=(6, 182, 212, 255))
    # Hàng phím rực rỡ + núm xoay
    cols = [(230,0,255,255), (167,139,250,255), (6,182,212,255), (255,20,68,255)]
    for i, c in enumerate(cols):
        x = 48 + i * 32
        d.rounded_rectangle([x, 86, x + 24, 108], radius=5, fill=c)
    d.ellipse([182, 84, 210, 112], fill=(241, 245, 249, 255), outline=(230, 0, 255, 255), width=4)
    for i in range(4):
        x = 48 + i * 35
        d.rounded_rectangle([x, 120, x + 26, 138], radius=5, fill=(52, 46, 94, 255))
    d.rounded_rectangle([70, 150, 186, 168], radius=6, fill=(255, 20, 68, 255))
    img.save(out)
except ImportError:
    w = h = 256
    rows = []
    for y in range(h):
        row = bytearray([0])
        for x in range(w):
            r, g, b, a = 15, 15, 35, 255
            if 12 <= x <= 244 and 12 <= y <= 244:
                r, g, b = 22, 19, 46
            if (12 <= x <= 21 or 235 <= x <= 244 or 12 <= y <= 21 or 235 <= y <= 244) and 12 <= x <= 244 and 12 <= y <= 244:
                r, g, b = 220, 38, 255
            if 34 <= x <= 222 and 68 <= y <= 188:
                r, g, b = 14, 13, 32
                if x <= 40 or x >= 216 or y <= 74 or y >= 182:
                    r, g, b = 6, 182, 212
                elif 86 <= y <= 108 and 48 <= x <= 172 and (x - 48) % 32 < 24:
                    cols = [(230,0,255),(167,139,250),(6,182,212),(255,20,68)]
                    r, g, b = cols[min(3, (x - 48) // 32)]
                elif 84 <= y <= 112 and 182 <= x <= 210:
                    r, g, b = 241, 245, 249
                elif 120 <= y <= 138 and 48 <= x <= 186 and (x - 48) % 35 < 26:
                    r, g, b = 52, 46, 94
                elif 150 <= y <= 168 and 70 <= x <= 186:
                    r, g, b = 255, 20, 68
            row.extend((r, g, b, a))
        rows.append(bytes(row))
    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xffffffff)
    ihdr = struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)
    with open(out, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(b"".join(rows), 9)) + chunk(b"IEND", b""))
PY
  if [ -f "$ICON_PNG_PATH" ]; then
    cp "$ICON_PNG_PATH" "$ICON_PNG_DIR/m75-studio.png"
    cp "$ICON_PNG_PATH" "$PIXMAP_DIR/m75-studio.png"
  fi
fi

cat > "$DESKTOP_PATH" <<EOF
[Desktop Entry]
Type=Application
Name=M75 Studio
GenericName=Keyboard RGB & Macro Configurator
Comment=Điều khiển LED RGB, Nhịp tim Tím-Đỏ, LED Viền 2 Bên, Nhảy theo nhạc & Macro cho XINMENG M75
Exec=$LAUNCHER_PATH
Icon=$DESKTOP_ICON
Terminal=false
Categories=Settings;HardwareSettings;
Keywords=keyboard;rgb;xinmeng;m75;macro;hid;
StartupNotify=true
StartupWMClass=m75-studio
EOF

refresh_desktop_caches
ok "Đã tạo biểu tượng & icon ứng dụng M75 Studio ($DESKTOP_ICON)."

# Cài đặt quy tắc udev (70- chạy trước 73-seat-late.rules) để truy cập XINMENG M75 không cần sudo
if [ "$NO_UDEV" -eq 0 ]; then
  UDEV_CONTENT='# XINMENG M75 USB Wired (0C45:8006) & 2.4GHz Dongle (05AC:024F)
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0c45", ATTRS{idProduct}=="8006", MODE="0666", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="0c45", ATTR{idProduct}=="8006", MODE="0666", TAG+="uaccess"
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="05ac", ATTRS{idProduct}=="024f", MODE="0666", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="05ac", ATTR{idProduct}=="024f", MODE="0666", TAG+="uaccess"'

  info "Đang cài quyền udev cho XINMENG M75 (cần mật khẩu sudo 1 lần duy nhất)..."
  if [ "$(id -u)" -eq 0 ]; then
    rm -f "$OLD_UDEV_DST"
    printf "%s\n" "$UDEV_CONTENT" > "$UDEV_DST"
    chmod 644 "$UDEV_DST"
    udevadm control --reload-rules && udevadm trigger --action=change --subsystem-match=hidraw --subsystem-match=usb && udevadm settle || true
    ok "Đã cài đặt udev rules thành công!"
  elif command -v sudo >/dev/null 2>&1 && [ -r /dev/tty ]; then
    if sudo rm -f "$OLD_UDEV_DST" </dev/tty \
      && printf "%s\n" "$UDEV_CONTENT" | sudo tee "$UDEV_DST" >/dev/null </dev/tty \
      && sudo chmod 644 "$UDEV_DST" </dev/tty \
      && sudo udevadm control --reload-rules </dev/tty \
      && sudo udevadm trigger --action=change --subsystem-match=hidraw --subsystem-match=usb </dev/tty; then
      sudo udevadm settle </dev/tty || true
      ok "Đã cài đặt udev rules thành công! Bàn phím M75 đã sẵn sàng."
    else
      warn "Bỏ qua bước cài udev rules. Bạn có thể cài lại sau bằng lệnh:"
      printf "  m75-studio --install-udev\n"
    fi
  else
    warn "Không thể gọi sudo tương tác. Chạy lệnh sau để cấp quyền nhận bàn phím M75:"
    printf "  m75-studio --install-udev\n"
  fi
fi

# Kiểm tra ~/.local/bin trong PATH
case ":$PATH:" in
  *":$BIN_DIR:"*) ;;
  *)
    warn "$BIN_DIR chưa có trong PATH. Thêm dòng sau vào ~/.bashrc hoặc ~/.zshrc:"
    printf "  export PATH=\"\$HOME/.local/bin:\$PATH\"\n"
    ;;
esac

printf "\n${c_green}✓ Cài đặt M75 Studio hoàn tất!${c_reset}\n"
printf "  • Mở ứng dụng:       ${c_cyan}m75-studio${c_reset}  (hoặc tìm 'M75 Studio' trong Menu ứng dụng)\n"
printf "  • Điều khiển từ ĐT:  Mở tab 'Cài đặt & Điện thoại' → quét mã QR Wi-Fi\n\n"
