#!/usr/bin/env bash
set -euo pipefail

OLD_RULES="/etc/udev/rules.d/99-xinmeng-m75.rules"
RULES_DST="/etc/udev/rules.d/70-xinmeng-m75.rules"
RULES_CONTENT='# Quy tắc udev cho bàn phím cơ XINMENG M75 (USB có dây & 2.4GHz Wireless Dongle)
# PHẢI đặt số < 73 (70-) để chạy TRƯỚC 73-seat-late.rules giúp TAG+="uaccess" có hiệu lực trên systemd.

# XINMENG M75 - Chế độ USB có dây (VID: 0x0C45, PID: 0x8006)
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="0c45", ATTRS{idProduct}=="8006", MODE="0666", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="0c45", ATTR{idProduct}=="8006", MODE="0666", TAG+="uaccess"

# XINMENG M75 - Chế độ 2.4GHz Dongle (VID: 0x05AC, PID: 0x024F)
KERNEL=="hidraw*", SUBSYSTEM=="hidraw", ATTRS{idVendor}=="05ac", ATTRS{idProduct}=="024f", MODE="0666", TAG+="uaccess"
SUBSYSTEM=="usb", ATTR{idVendor}=="05ac", ATTR{idProduct}=="024f", MODE="0666", TAG+="uaccess"'

echo "Đang cài đặt quy tắc udev cho XINMENG M75 vào $RULES_DST..."
if [ "$(id -u)" -eq 0 ]; then
  rm -f "$OLD_RULES"
  printf '%s\n' "$RULES_CONTENT" > "$RULES_DST"
  chmod 644 "$RULES_DST"
  udevadm control --reload-rules
  udevadm trigger --action=change --subsystem-match=hidraw --subsystem-match=usb
  udevadm settle || true
else
  sudo rm -f "$OLD_RULES"
  printf '%s\n' "$RULES_CONTENT" | sudo tee "$RULES_DST" >/dev/null
  sudo chmod 644 "$RULES_DST"
  sudo udevadm control --reload-rules
  sudo udevadm trigger --action=change --subsystem-match=hidraw --subsystem-match=usb
  sudo udevadm settle || true
fi

# Kiểm tra ngay quyền truy cập các hidraw thuộc M75
FOUND=0
for d in /sys/class/hidraw/hidraw*; do
  [ -f "$d/device/uevent" ] || continue
  if grep -qiE '05AC:0000024F|0C45:00008006' "$d/device/uevent"; then
    DEV="/dev/$(basename "$d")"
    FOUND=1
    ls -l "$DEV"
  fi
done

if [ "$FOUND" -eq 1 ]; then
  echo "✓ Đã mở quyền thành công cho XINMENG M75! Quay lại M75 Studio bấm 'Quét lại' (hoặc đợi 3 giây)."
else
  echo "✓ Đã cài đặt udev rules thành công! Cắm bàn phím M75 (USB hoặc 2.4GHz) rồi mở M75 Studio."
fi
