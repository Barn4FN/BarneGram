#!/usr/bin/env bash
# Run inside the standard Telegram Desktop environment.
set -euo pipefail

cd "$(dirname "$0")/.."
config=${CONFIG:-Debug}
case "$config" in
    Debug|Release) ;;
    *) echo "Use Debug or Release." >&2; exit 1 ;;
esac
test ! -e Telegram/build/target || { echo "Use a public checkout." >&2; exit 1; }
args=(-DTDESKTOP_API_TEST=ON)
if [[ ${BUILD_KIND:-test} == release ]]; then
    [[ ${TDESKTOP_API_ID:-} =~ ^[1-9][0-9]{0,9}$ && ${TDESKTOP_API_HASH:-} =~ ^[A-Fa-f0-9]{32}$ ]] ||
        { echo "Set both Telegram application credentials." >&2; exit 1; }
    args=(-DTDESKTOP_API_TEST=OFF "-DTDESKTOP_API_ID=$TDESKTOP_API_ID" "-DTDESKTOP_API_HASH=$TDESKTOP_API_HASH")
elif [[ ${BUILD_KIND:-test} != test ]]; then
    echo "Use test or release." >&2
    exit 1
fi

wait_for_build() {
    if [[ -f .agents/skills/process-inbox/scripts/workspace.py ]]; then
        python3 .agents/skills/process-inbox/scripts/workspace.py build-wait
    fi
}
python3 Telegram/build/check_barnegram.py
wait_for_build
python3 Telegram/configure.py "${args[@]}" \
    "-DCMAKE_CONFIGURATION_TYPES=$config" \
    "-DCMAKE_C_FLAGS_DEBUG=-O0 -fpch-preprocess" \
    "-DCMAKE_CXX_FLAGS_DEBUG=-O0 -fpch-preprocess" \
    "-DCMAKE_C_FLAGS_RELEASE=-O2 -DNDEBUG" \
    "-DCMAKE_CXX_FLAGS_RELEASE=-O2 -DNDEBUG" \
    -DDESKTOP_APP_ENABLE_LTO:BOOL=OFF \
    -DDESKTOP_APP_DISABLE_AUTOUPDATE=OFF \
    -DDESKTOP_APP_DISABLE_CRASH_REPORTS=OFF
unset args TDESKTOP_API_ID TDESKTOP_API_HASH
grep -qx 'DESKTOP_APP_ENABLE_LTO:BOOL=OFF' out/CMakeCache.txt
wait_for_build
cmake --build out --config "$config" --target Telegram --parallel "${BUILD_JOBS:-4}"
test -x "out/$config/BarneGram"
test -x "out/$config/TelegramHelpers/TelegramWidgetHelper"
