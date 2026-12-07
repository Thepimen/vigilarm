#!/bin/sh
set -eu

if ! id minisiem >/dev/null 2>&1; then
  useradd --system --no-create-home --shell /sbin/nologin minisiem
fi

install -m 0755 /tmp/mini-siem /usr/local/bin/mini-siem
install -m 0644 /tmp/mini-siem.service /etc/systemd/system/mini-siem.service
install -m 0644 /tmp/60_mini_siem.nft /etc/nftables.d/60_mini_siem.nft

nft -c -f /etc/nftables.nft
systemctl reload nftables
systemctl daemon-reload
systemctl enable --now mini-siem
systemctl restart mini-siem

rm -f /tmp/mini-siem /tmp/mini-siem.service /tmp/60_mini_siem.nft /tmp/install_remote.sh

echo "=== MINI-SIEM SERVICE STATUS ==="
systemctl status mini-siem --no-pager -n 10
