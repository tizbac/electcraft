#!/usr/bin/env bash
# Build Linux release packages: .deb, .rpm and a portable .tar.gz.
# Usage: scripts/package-linux.sh [--skip-build]
# Environment:
#   ELECTCRAFT_VERSION   override version (default: workspace Cargo.toml)
#   ELECTCRAFT_BIN_DIR   directory containing electcraft and electcraft-cli
#   ELECTCRAFT_SKIP_RPM  set to 1 to skip rpmbuild (local testing only)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="${ELECTCRAFT_VERSION:-$(awk '
  /^\[/ { in_pkg = ($0 == "[workspace.package]"); next }
  in_pkg && $1 == "version" { gsub(/[" ]/, "", $3); print $3; exit }
' Cargo.toml)}"
[[ -n "$VERSION" ]] || { echo "error: could not read workspace version" >&2; exit 1; }

if [[ "${1:-}" != "--skip-build" ]]; then
  cargo build --release --locked -p electcraft -p electcraft-cli
fi

BIN_DIR="${ELECTCRAFT_BIN_DIR:-$ROOT/target/release}"
[[ -x "$BIN_DIR/electcraft" ]] || { echo "error: $BIN_DIR/electcraft not found" >&2; exit 1; }
[[ -x "$BIN_DIR/electcraft-cli" ]] || { echo "error: $BIN_DIR/electcraft-cli not found" >&2; exit 1; }

DIST="$ROOT/dist/release"
WORK="$ROOT/target/linux-package"
STAGE="$WORK/root"
rm -rf "$WORK"
mkdir -p "$DIST" "$STAGE"

install -Dm755 "$BIN_DIR/electcraft" "$STAGE/usr/bin/electcraft"
install -Dm755 "$BIN_DIR/electcraft-cli" "$STAGE/usr/bin/electcraft-cli"
install -Dm644 packaging/linux/electcraft.desktop "$STAGE/usr/share/applications/electcraft.desktop"
install -Dm644 assets/electcraft.svg "$STAGE/usr/share/icons/hicolor/scalable/apps/electcraft.svg"
install -Dm644 assets/electcraft.png "$STAGE/usr/share/icons/hicolor/256x256/apps/electcraft.png"
install -Dm644 README.md "$STAGE/usr/share/doc/electcraft/README.md"
install -Dm644 LICENSE "$STAGE/usr/share/doc/electcraft/LICENSE"
mkdir -p "$STAGE/usr/share/doc/electcraft/examples"
cp examples/*.ecsch "$STAGE/usr/share/doc/electcraft/examples/"

# Portable Linux archive (in addition to deb/rpm).
TAR_NAME="electcraft-${VERSION}-linux-x86_64-portable"
TAR_DIR="$WORK/$TAR_NAME"
mkdir -p "$TAR_DIR/examples"
cp "$BIN_DIR/electcraft" "$TAR_DIR/electcraft"
cp "$BIN_DIR/electcraft-cli" "$TAR_DIR/electcraft-cli"
chmod 755 "$TAR_DIR/electcraft" "$TAR_DIR/electcraft-cli"
cp README.md LICENSE "$TAR_DIR/"
cp examples/*.ecsch "$TAR_DIR/examples/"
cp packaging/linux/electcraft.desktop assets/electcraft.svg assets/electcraft.png "$TAR_DIR/"
tar -C "$WORK" -czf "$DIST/$TAR_NAME.tar.gz" "$TAR_NAME"
echo "wrote $DIST/$TAR_NAME.tar.gz"

# ---------------------------------------------------------------------------
# Debian package (.deb)
# ---------------------------------------------------------------------------
DEB_ARCH="$(dpkg --print-architecture)"
DEBIAN="$STAGE/DEBIAN"
mkdir -p "$DEBIAN"
INSTALLED_SIZE="$(du -sk --exclude=DEBIAN "$STAGE" | cut -f1)"
cat > "$DEBIAN/control" <<CONTROL
Package: electcraft
Version: ${VERSION}
Section: electronics
Priority: optional
Architecture: ${DEB_ARCH}
Maintainer: Tiziano Bacocco <tizbac2@gmail.com>
Homepage: https://github.com/tizbac/electcraft
Depends: libc6, libgcc-s1
Installed-Size: ${INSTALLED_SIZE}
Description: Editor di schemi elettrici unifilari e multifilari
 ElectCraft e' un editor di schemi elettrici unifilari e multifilari per
 impianti elettrici e quadri, con libreria simboli CEI, calcolo sezioni e
 corrente di corto presunta, esportazione SVG/PDF/DXF e stampa.
CONTROL
cat > "$DEBIAN/postinst" <<'POSTINST'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
POSTINST
cat > "$DEBIAN/postrm" <<'POSTRM'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
POSTRM
chmod 755 "$DEBIAN/postinst" "$DEBIAN/postrm"
DEB="$DIST/electcraft_${VERSION}_${DEB_ARCH}.deb"
rm -f "$DEB"
dpkg-deb --build --root-owner-group "$STAGE" "$DEB"
echo "wrote $DEB"

# ---------------------------------------------------------------------------
# RPM package (.rpm)
# ---------------------------------------------------------------------------
if [[ "${ELECTCRAFT_SKIP_RPM:-0}" != "1" ]]; then
  command -v rpmbuild >/dev/null || { echo "error: rpmbuild not found (install rpm)" >&2; exit 1; }
  rm -rf "$DEBIAN"
  RPMBUILD="$WORK/rpmbuild"
  mkdir -p "$RPMBUILD/RPMS" "$RPMBUILD/RPMS/x86_64"
  rpmbuild -bb \
    --define "_topdir $RPMBUILD" \
    --define "_electcraft_version $VERSION" \
    --define "_electcraft_root $STAGE" \
    --define "_rpmdir $WORK/rpms" \
    packaging/linux/electcraft.spec
  RPM="$(find "$WORK/rpms" -name 'electcraft-*.rpm' -print -quit)"
  [[ -n "$RPM" ]] || { echo "error: rpmbuild produced no rpm" >&2; exit 1; }
  rm -f "$DIST"/electcraft-*.x86_64.rpm
  cp "$RPM" "$DIST/"
  echo "wrote $DIST/$(basename "$RPM")"
else
  echo "skipping rpm build (ELECTCRAFT_SKIP_RPM=1)"
fi

ls -lh "$DIST"
