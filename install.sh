#!/usr/bin/env bash
set -euo pipefail

# M75 Studio — Trình cài đặt 1 dòng lệnh cho Linux
# Dùng: curl -fsSL https://raw.githubusercontent.com/Reno-666/m75-studio/main/install.sh | bash

REPO="Reno-666/m75-studio"
INSTALL_DIR="$HOME/.local/share/m75-studio"
BIN_DIR="$HOME/.local/bin"
APP_DIR="$HOME/.local/share/applications"
ICON_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"
APPIMAGE_PATH="$INSTALL_DIR/M75-Studio-x86_64.AppImage"
LAUNCHER_PATH="$BIN_DIR/m75-studio"
DESKTOP_PATH="$APP_DIR/m75-studio.desktop"
ICON_PATH="$ICON_DIR/m75-studio.svg"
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
      echo "M75 Studio Installer"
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

if [ "$UNINSTALL" -eq 1 ]; then
  info "Đang gỡ bỏ M75 Studio..."
  rm -rf "$INSTALL_DIR" "$LAUNCHER_PATH" "$DESKTOP_PATH" "$ICON_PATH"
  if [ -f "$UDEV_DST" ] || [ -f "$OLD_UDEV_DST" ]; then
    warn "Để xóa udev rule, chạy: sudo rm -f $UDEV_DST $OLD_UDEV_DST && sudo udevadm control --reload-rules"
  fi
  command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
  ok "Đã gỡ bỏ M75 Studio thành công."
  exit 0
fi

printf "\n${c_violet}╔════════════════════════════════════════════════════════╗${c_reset}\n"
printf "${c_violet}║   M75 STUDIO — XINMENG M75 Pro Configurator (Linux)    ║${c_reset}\n"
printf "${c_violet}╚════════════════════════════════════════════════════════╝${c_reset}\n\n"

mkdir -p "$INSTALL_DIR" "$BIN_DIR" "$APP_DIR" "$ICON_DIR"

ARCH="$(uname -m)"
INSTALLED_MODE=""

if [ "$FROM_SOURCE" -eq 0 ] && [ "$ARCH" = "x86_64" ]; then
  URL="https://github.com/$REPO/releases/latest/download/M75-Studio-x86_64.AppImage"
  info "Đang tải M75-Studio-x86_64.AppImage từ GitHub Releases..."
  if curl -fL --progress-bar "$URL" -o "$APPIMAGE_PATH.tmp"; then
    mv "$APPIMAGE_PATH.tmp" "$APPIMAGE_PATH"
    chmod +x "$APPIMAGE_PATH"
    INSTALLED_MODE="appimage"
    ok "Đã tải AppImage tại $APPIMAGE_PATH"
  else
    rm -f "$APPIMAGE_PATH.tmp"
    warn "Không tải được AppImage từ Release, chuyển sang phương án biên dịch từ mã nguồn..."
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
  info "Đang clone mã nguồn và biên dịch bản release (0 external crates, rất nhanh)..."
  git clone --depth 1 "https://github.com/$REPO.git" "$TMP_SRC/m75-studio"
  (cd "$TMP_SRC/m75-studio" && cargo build --release)
  cp "$TMP_SRC/m75-studio/target/release/m75-studio" "$INSTALL_DIR/m75-studio-bin"
  chmod +x "$INSTALL_DIR/m75-studio-bin"
  INSTALLED_MODE="binary"
  ok "Đã biên dịch thành công binary gốc tại $INSTALL_DIR/m75-studio-bin"
fi

# Tạo wrapper thông minh tại ~/.local/bin/m75-studio
# Tự động bật APPIMAGE_EXTRACT_AND_RUN=1 nếu hệ thống Linux mới chưa cài libfuse2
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

# Tạo icon SVG & Desktop Entry để mở trực tiếp từ menu ứng dụng
cat > "$ICON_PATH" <<'EOF'
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#1A1738"/>
      <stop offset="100%" stop-color="#0F0F23"/>
    </linearGradient>
    <linearGradient id="accent" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#7C3AED"/>
      <stop offset="55%" stop-color="#06B6D4"/>
      <stop offset="100%" stop-color="#F43F5E"/>
    </linearGradient>
  </defs>
  <rect x="6" y="6" width="116" height="116" rx="28" fill="url(#bg)" stroke="url(#accent)" stroke-width="4"/>
  <rect x="20" y="36" width="88" height="56" rx="12" fill="#131229" stroke="#2D2A52" stroke-width="2.5"/>
  <rect x="28" y="45" width="12" height="10" rx="3" fill="#7C3AED"/>
  <rect x="44" y="45" width="12" height="10" rx="3" fill="#A78BFA"/>
  <rect x="60" y="45" width="12" height="10" rx="3" fill="#06B6D4"/>
  <rect x="76" y="45" width="12" height="10" rx="3" fill="#F43F5E"/>
  <circle cx="96" cy="50" r="6" fill="#E2E8F0" stroke="#7C3AED" stroke-width="2"/>
  <rect x="28" y="60" width="14" height="10" rx="3" fill="#2A274A"/>
  <rect x="46" y="60" width="14" height="10" rx="3" fill="#2A274A"/>
  <rect x="64" y="60" width="14" height="10" rx="3" fill="#2A274A"/>
  <rect x="82" y="60" width="18" height="10" rx="3" fill="#2A274A"/>
  <rect x="38" y="75" width="52" height="9" rx="3" fill="url(#accent)"/>
</svg>
EOF

cat > "$DESKTOP_PATH" <<EOF
[Desktop Entry]
Type=Application
Name=M75 Studio
GenericName=Keyboard RGB & Macro Configurator
Comment=Điều khiển LED RGB, Nhảy theo nhạc, Keymap, Macro & Pro Studio cho bàn phím XINMENG M75
Exec=$LAUNCHER_PATH
Icon=m75-studio
Terminal=false
Categories=Settings;HardwareSettings;
Keywords=keyboard;rgb;xinmeng;m75;macro;hid;
StartupNotify=true
StartupWMClass=m75-studio
EOF

command -v update-desktop-database >/dev/null 2>&1 && update-desktop-database "$APP_DIR" >/dev/null 2>&1 || true
ok "Đã tạo biểu tượng ứng dụng M75 Studio trong Menu hệ thống."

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
printf "  • Chạy trên Linux:   ${c_cyan}m75-studio${c_reset}  (hoặc tìm 'M75 Studio' trong Menu ứng dụng)\n"
printf "  • Dùng trên iOS/Android qua Wi-Fi: mở tab 'Cài đặt & Điện thoại' rồi quét mã QR\n"
printf "  • Tải ứng dụng Android Native APK (OTG + BT): https://github.com/%s/releases/latest\n\n" "$REPO"
