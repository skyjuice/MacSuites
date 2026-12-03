#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="MacSuites"
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1)"
BUNDLE_DIR="$ROOT_DIR/target/bundle/${APP_NAME}.app"
CONTENTS_DIR="$BUNDLE_DIR/Contents"
MACOS_DIR="$CONTENTS_DIR/MacOS"
RESOURCES_DIR="$CONTENTS_DIR/Resources"
ICONSET_DIR="$ROOT_DIR/target/bundle/${APP_NAME}.iconset"
BASE_PNG="$ROOT_DIR/target/bundle/${APP_NAME}_1024.png"

if [[ "${1:-}" != "--skip-build" ]]; then
  echo "==> Building release binary..."
  cargo build --release -p macsuites --manifest-path "$ROOT_DIR/Cargo.toml"
fi

echo "==> Assembling ${BUNDLE_DIR}..."
rm -rf "$BUNDLE_DIR" "$ICONSET_DIR" "$BASE_PNG"
mkdir -p "$MACOS_DIR" "$RESOURCES_DIR" "$ICONSET_DIR"

cp "$ROOT_DIR/target/release/macsuites" "$MACOS_DIR/macsuites"
chmod +x "$MACOS_DIR/macsuites"

echo "==> Generating Liquid Glass MacSuites app icon (.icns)..."
python3 - "$BASE_PNG" <<'PYEOF'
import math, struct, sys, zlib

out_path = sys.argv[1]
size = 1024

def clamp(v, lo=0.0, hi=1.0):
    return lo if v < lo else (hi if v > hi else v)

def smoothstep(e0, e1, x):
    t = clamp((x - e0) / (e1 - e0))
    return t * t * (3.0 - 2.0 * t)

def sd_rounded_box(px, py, bx, by, r):
    qx = abs(px) - bx + r
    qy = abs(py) - by + r
    return math.hypot(max(qx, 0.0), max(qy, 0.0)) + min(max(qx, qy), 0.0) - r

raw = bytearray()
inv_s = 2.0 / (size - 1)

for y in range(size):
    raw.append(0)
    ny = y * inv_s - 1.0
    for x in range(size):
        nx = x * inv_s - 1.0

        # Apple-style superellipse squircle
        r_sq = (abs(nx) ** 5 + abs(ny) ** 5) ** 0.2
        if r_sq > 0.915:
            raw.extend((0, 0, 0, 0))
            continue

        aa = 1.0 - smoothstep(0.902, 0.915, r_sq)

        # Deep indigo-to-cobalt Liquid Glass gradient
        t_diag = clamp((nx * 0.45 + ny * 0.55 + 1.0) * 0.5)
        br = 20 + (1.0 - t_diag) * 28 + smoothstep(0.0, -0.8, ny) * 26
        bg = 48 + (1.0 - t_diag) * 68 + smoothstep(0.2, -0.9, ny) * 44
        bb = 128 + (1.0 - t_diag) * 116

        # Subtle luminous aurora bloom
        bloom = math.exp(-((nx + 0.35) ** 2 + (ny + 0.45) ** 2) * 3.2)
        br += bloom * 45
        bg += bloom * 85
        bb += bloom * 115

        # Top glass specular sheen + rim light
        sheen = smoothstep(0.25, -0.9, ny) * (1.0 - smoothstep(0.70, 0.90, r_sq)) * 0.24
        rim = smoothstep(0.84, 0.902, r_sq) * (0.55 if ny < 0.1 else 0.22)

        r = br + sheen * 210 + rim * 165
        g = bg + sheen * 225 + rim * 185
        b = bb + sheen * 255 + rim * 220

        # 2x2 MacSuites rounded glass tiles
        tiles = [
            (-0.24, -0.24, (96, 165, 250), True),   # MacMouse Cobalt
            ( 0.24, -0.24, (167, 139, 250), True),  # MacKeys Violet
            (-0.24,  0.24, (52, 211, 153), True),   # MacSweep Emerald
            ( 0.24,  0.24, (56, 189, 248), False),  # MacTunes / Suite Ring
        ]
        for cx, cy, (tr, tg, tb), filled in tiles:
            d = sd_rounded_box(nx - cx, ny - cy, 0.185, 0.185, 0.068)
            if filled:
                cov = 1.0 - smoothstep(-0.008, 0.008, d)
                if cov > 0.0:
                    # Frosted glass tile with subtle top gloss
                    gloss = smoothstep(0.16, -0.18, ny - cy) * 0.34
                    tile_r = tr * 0.55 + 255 * (0.45 + gloss * 0.25)
                    tile_g = tg * 0.55 + 255 * (0.45 + gloss * 0.25)
                    tile_b = tb * 0.55 + 255 * (0.45 + gloss * 0.25)
                    r = r * (1.0 - cov) + tile_r * cov
                    g = g * (1.0 - cov) + tile_g * cov
                    b = b * (1.0 - cov) + tile_b * cov
            else:
                ring_d = abs(d + 0.022) - 0.028
                cov = 1.0 - smoothstep(-0.008, 0.008, ring_d)
                if cov > 0.0:
                    r = r * (1.0 - cov) + 242 * cov
                    g = g * (1.0 - cov) + 248 * cov
                    b = b * (1.0 - cov) + 255 * cov

        raw.append(int(clamp(r, 0, 255)))
        raw.append(int(clamp(g, 0, 255)))
        raw.append(int(clamp(b, 0, 255)))
        raw.append(int(clamp(aa * 255, 0, 255)))

def png_chunk(tag, data):
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
idat = zlib.compress(bytes(raw), 6)
with open(out_path, "wb") as f:
    f.write(b"\x89PNG\r\n\x1a\n")
    f.write(png_chunk(b"IHDR", ihdr))
    f.write(png_chunk(b"IDAT", idat))
    f.write(png_chunk(b"IEND", b""))
PYEOF

for sz in 16 32 128 256 512; do
  sips -z "$sz" "$sz" "$BASE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}.png" >/dev/null
  sz2=$((sz * 2))
  sips -z "$sz2" "$sz2" "$BASE_PNG" --out "$ICONSET_DIR/icon_${sz}x${sz}@2x.png" >/dev/null
done
iconutil -c icns "$ICONSET_DIR" -o "$RESOURCES_DIR/AppIcon.icns"
rm -rf "$ICONSET_DIR" "$BASE_PNG"

cat > "$CONTENTS_DIR/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>en</string>
    <key>CFBundleDisplayName</key>
    <string>MacSuites</string>
    <key>CFBundleExecutable</key>
    <string>macsuites</string>
    <key>CFBundleIconFile</key>
    <string>AppIcon</string>
    <key>CFBundleIdentifier</key>
    <string>com.macsuites.launcher</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>MacSuites</string>
    <key>CFBundlePackageType</key>
    <string>APPL</string>
    <key>CFBundleShortVersionString</key>
    <string>${VERSION}</string>
    <key>CFBundleVersion</key>
    <string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key>
    <string>14.0</string>
    <key>NSHighResolutionCapable</key>
    <true/>
</dict>
</plist>
EOF

SIGN_ID="${CODESIGN_IDENTITY:--}"
if [[ "$SIGN_ID" != "-" ]]; then
  echo "==> Code-signing ${BUNDLE_DIR} with Developer ID..."
  codesign --force --deep --options runtime --timestamp --sign "$SIGN_ID" "$BUNDLE_DIR" || {
    echo "    (Developer ID signing unavailable, falling back to ad-hoc signature)"
    codesign --force --deep --sign - "$BUNDLE_DIR" >/dev/null 2>&1 || true
  }
else
  echo "==> Ad-hoc code-signing ${BUNDLE_DIR}..."
  codesign --force --deep --sign - "$BUNDLE_DIR" >/dev/null 2>&1 || true
fi

echo "==> Done! Bundle ready at: ${BUNDLE_DIR}"
