#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
RULES_SRC="$SCRIPT_DIR/99-xinmeng-m75.rules"
RULES_DST="/etc/udev/rules.d/99-xinmeng-m75.rules"

if [ ! -f "$RULES_SRC" ]; then
  echo "Không tìm thấy tệp quy tắc udev: $RULES_SRC" >&2
  exit 1
fi

echo "Đang cài đặt quy tắc udev cho XINMENG M75 vào $RULES_DST..."
if [ "$(id -u)" -eq 0 ]; then
  install -m 644 "$RULES_SRC" "$RULES_DST"
  udevadm control --reload-rules
  udevadm trigger --subsystem-match=hidraw --subsystem-match=usb
else
  sudo install -m 644 "$RULES_SRC" "$RULES_DST"
  sudo udevadm control --reload-rules
  sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb
fi
echo "Đã cài đặt udev rules thành công! Bạn có thể dùng M75 Studio ngay mà không cần sudo."
