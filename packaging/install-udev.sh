#!/usr/bin/env bash
set -euo pipefail

RULES_DST="/etc/udev/rules.d/99-xinmeng-m75.rules"
RULES_CONTENT='# Quy tắc udev cho bàn phím cơ XINMENG M75 (USB có dây & 2.4GHz Wireless Dongle)
# Cấp quyền đọc/ghi hidraw cho người dùng hiện tại không cần chạy sudo.

# XINMENG M75 - Chế độ USB có dây (VID: 0x0C45, PID: 0x8006)
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0c45", ATTRS{idProduct}=="8006", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="0c45", ATTR{idProduct}=="8006", MODE="0660", TAG+="uaccess"

# XINMENG M75 - Chế độ 2.4GHz Dongle (VID: 0x05AC, PID: 0x024F)
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="05ac", ATTRS{idProduct}=="024f", MODE="0660", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="05ac", ATTR{idProduct}=="024f", MODE="0660", TAG+="uaccess"'

echo "Đang cài đặt quy tắc udev cho XINMENG M75 vào $RULES_DST..."
if [ "$(id -u)" -eq 0 ]; then
  printf '%s\n' "$RULES_CONTENT" > "$RULES_DST"
  chmod 644 "$RULES_DST"
  udevadm control --reload-rules
  udevadm trigger --subsystem-match=hidraw --subsystem-match=usb
else
  printf '%s\n' "$RULES_CONTENT" | sudo tee "$RULES_DST" >/dev/null
  sudo chmod 644 "$RULES_DST"
  sudo udevadm control --reload-rules
  sudo udevadm trigger --subsystem-match=hidraw --subsystem-match=usb
fi
echo "Đã cài đặt udev rules thành công! Hãy bấm 'Quét lại' trong M75 Studio (hoặc rút cắm lại dongle 2.4G nếu cần)."
