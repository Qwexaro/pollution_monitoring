#!/usr/bin/env bash
set -euo pipefail

APP_NAME="PollutionMonitoring"
APP_ID="pollution-monitoring"
BIN_NAME="pollution_monitoring"
ARCH="x86_64"
GH_USER="qwexaro"
VERSION=$(grep -m1 "^version" Cargo.toml | cut -d '"' -f2)

echo "1. Сборка релизного бинарника..."
cargo build --release

echo "2. Подготовка структуры AppDir..."
rm -rf AppDir
mkdir -p AppDir/usr/bin
mkdir -p AppDir/usr/lib
mkdir -p AppDir/usr/share/applications
mkdir -p AppDir/usr/share/metainfo

cp "target/release/${BIN_NAME}" "AppDir/usr/bin/${APP_NAME}"
chmod +x "AppDir/usr/bin/${APP_NAME}"

echo "3. Копирование нестандартных динамических зависимостей (если есть)..."
ldd "target/release/${BIN_NAME}" | awk '/=> \// {print $3}' | while read -r lib; do
    base=$(basename "$lib")
    case "$base" in
        libc.so*|libm.so*|libdl.so*|librt.so*|libpthread.so*|libgcc_s.so*|libstdc++.so*|ld-linux*|libGL*|libEGL*|libX11*|libxcb*|libwayland*|libdrm*|libgbm*|libvulkan*|libfontconfig*|libfreetype*|libdbus*|libglib*|libgobject*|libgio*|libgtk*|libgdk*|libpango*|libcairo*|libatk*|libxkbcommon*)
            ;;
        *)
            cp -nL "$lib" AppDir/usr/lib/ 2>/dev/null || true
            ;;
    esac
done

echo "4. Создание .desktop, metainfo и пустых заглушек для AppImage..."
touch "AppDir/${APP_ID}.png" "AppDir/.DirIcon"

cat << EOF > "AppDir/${APP_ID}.desktop"
[Desktop Entry]
Type=Application
Name=PollutionMonitoring
Comment=Environmental Pollution Monitoring System
Exec=AppRun
Icon=${APP_ID}
StartupWMClass=${BIN_NAME}
Categories=Utility;Database;
Terminal=false
X-AppImage-Version=${VERSION}
EOF
cp "AppDir/${APP_ID}.desktop" AppDir/usr/share/applications/

cat << EOF > "AppDir/usr/share/metainfo/io.github.${GH_USER}.${BIN_NAME}.metainfo.xml"
<?xml version="1.0" encoding="UTF-8"?>
<component type="desktop-application">
  <id>io.github.${GH_USER}.${BIN_NAME}</id>
  <name>PollutionMonitoring</name>
  <summary>Environmental Pollution Monitoring System</summary>
  <developer id="io.github.${GH_USER}">
    <name>Qwexaro</name>
  </developer>
  <metadata_license>CC0-1.0</metadata_license>
  <project_license>MIT</project_license>
  <description>
    <p>Desktop application for industrial emission monitoring with SQLite and RBAC.</p>
  </description>
  <releases>
    <release version="${VERSION}" date="$(date +%Y-%m-%d)"/>
  </releases>
</component>
EOF

cat << EOF > "AppDir/AppRun"
#!/usr/bin/env bash
SELF=\$(readlink -f "\$0")
HERE=\${SELF%/*}
export LD_LIBRARY_PATH="\${HERE}/usr/lib:\${LD_LIBRARY_PATH:-}"
exec "\${HERE}/usr/bin/${APP_NAME}" "\$@"
EOF
chmod +x "AppDir/AppRun"

echo "5. Упаковка в AppImage..."
if command -v appimagetool >/dev/null 2>&1; then
    TOOL="appimagetool"
else
    if [ ! -f appimagetool-x86_64.AppImage ]; then
        PROTO="https"
        HOST="github.com"
        REPO="AppImage/appimagetool"
        FILE="appimagetool-x86_64.AppImage"
        curl -fSL -o "$FILE" "${PROTO}://${HOST}/${REPO}/releases/download/continuous/${FILE}"
        chmod +x "$FILE"
    fi
    TOOL="./appimagetool-x86_64.AppImage"
fi

ARCH=${ARCH} APPIMAGE_EXTRACT_AND_RUN=1 "$TOOL" \
    --updateinformation "gh-releases-zsync|qwexaro|pollution_monitoring|latest|${APP_NAME}-*-\${ARCH}.AppImage.zsync" \
    AppDir "${APP_NAME}-${ARCH}.AppImage"

echo "Сборка завершена: ${APP_NAME}-${ARCH}.AppImage"
