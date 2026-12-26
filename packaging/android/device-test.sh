#!/usr/bin/env bash
set -euo pipefail

repo_root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd -P)
apk=$(realpath -e -- "${1:?Usage: device-test.sh APK}")
report_dir=$(realpath -m -- "${REBORN_ANDROID_REPORT_DIR:-$HOME/iav-build/android/verification}")
case "$report_dir/" in
  "$repo_root/"*) echo "Verification reports must be outside the repository" >&2; exit 1 ;;
esac
mkdir -p "$report_dir"
stamp=$(date -u +%Y%m%dT%H%M%SZ)
report="$report_dir/android-verification-$stamp-$$.txt"
log="$report_dir/android-logcat-$stamp-$$.log"
raw_log="$report_dir/.android-logcat-$stamp-$$.tmp"
sha=$(sha256sum "$apk" | cut -d ' ' -f 1)

cat >"$report" <<EOF
Android verification report
UTC: $stamp
APK: $apk
SHA-256: $sha
Static checks: PASS (build.sh --verify)
Static scope: ZIP contents/alignment, signature, package/launcher, DEX, AArch64 ELF and JNI exports.
Runtime limit: smoke test only; no APK import, game rendering, touch/audio or broader device validation.
EOF
: >"$log"

if ! command -v adb >/dev/null 2>&1; then
  printf 'Runtime smoke test: SKIPPED (adb is not installed)\nError log: %s\n' "$log" >>"$report"
  echo "Runtime smoke test skipped; adb is unavailable."
  echo "Report: $report"
  exit 0
fi

devices=$(adb devices -l 2>&1) || {
  printf 'Runtime smoke test: SKIPPED (adb devices failed)\n%s\n' "$devices" >>"$report"
  echo "Runtime smoke test skipped; adb could not enumerate devices."
  echo "Report: $report"
  exit 0
}
{
  printf 'ADB devices:\n%s\n' "$devices"
} >>"$report"
online=$(awk 'NR > 1 && $2 == "device" { print $1 }' <<<"$devices")

if [[ -n ${REBORN_ANDROID_DEVICE:-} ]]; then
  serial=$REBORN_ANDROID_DEVICE
  if ! awk -v serial="$serial" 'NR > 1 && $1 == serial && $2 == "device" { found = 1 } END { exit !found }' <<<"$devices"; then
    printf 'Runtime smoke test: FAIL (requested device %s is not online)\n' "$serial" >>"$report"
    echo "Requested Android device is not online; see $report."
    exit 1
  fi
elif [[ $(wc -l <<<"$online") -eq 1 && -n $online ]]; then
  serial=$online
elif [[ -z $online ]]; then
  printf 'Runtime smoke test: SKIPPED (no online emulator or device; offline devices are listed above)\nError log: %s\n' "$log" >>"$report"
  echo "Runtime smoke test skipped; no online Android device."
  echo "Report: $report"
  exit 0
else
  printf 'Runtime smoke test: SKIPPED (multiple online devices; set REBORN_ANDROID_DEVICE)\nError log: %s\n' "$log" >>"$report"
  echo "Runtime smoke test skipped; select one device with REBORN_ANDROID_DEVICE."
  echo "Report: $report"
  exit 0
fi

printf 'Selected device: %s\n' "$serial" >>"$report"
printf 'Runtime action: adb install -r and launch org.reborn.app/.Launcher; existing app data is not cleared.\n' >>"$report"

adb -s "$serial" logcat -v brief -s AndroidRuntime:E DEBUG:E libc:F >"$raw_log" 2>&1 &
logcat_pid=$!
cleanup() {
  kill "$logcat_pid" 2>/dev/null || true
  wait "$logcat_pid" 2>/dev/null || true
  if [[ -f $raw_log ]]; then
    mv -f "$raw_log" "$log"
  fi
}
trap cleanup EXIT

if ! install_output=$(adb -s "$serial" install -r "$apk" 2>&1); then
  printf 'Install output:\n%s\nRuntime smoke test: FAIL (installation failed)\nError log: %s\n' \
    "$install_output" "$log" >>"$report"
  echo "Android install failed; see $report and $log."
  exit 1
fi
printf 'Install: PASS\n%s\n' "$install_output" >>"$report"

if ! start_output=$(adb -s "$serial" shell am start -W -n org.reborn.app/.Launcher 2>&1) ||
   ! grep -Fq 'Status: ok' <<<"$start_output"; then
  printf 'Launch output:\n%s\nRuntime smoke test: FAIL (launcher did not report success)\nError log: %s\n' \
    "$start_output" "$log" >>"$report"
  echo "Android launch failed; see $report and $log."
  exit 1
fi
printf 'Launch: PASS\n%s\n' "$start_output" >>"$report"
sleep 5
if ! process=$(adb -s "$serial" shell pidof org.reborn.app 2>&1) || [[ -z $process ]]; then
  printf 'Process check: FAIL\n%s\nRuntime smoke test: FAIL (launcher process not running)\nError log: %s\n' \
    "$process" "$log" >>"$report"
  echo "Android launcher exited; see $report and $log."
  exit 1
fi
printf 'Process check: PASS (org.reborn.app PID %s)\n' "$process" >>"$report"

cleanup
trap - EXIT
if grep -Eq 'FATAL EXCEPTION|Fatal signal' "$log"; then
  printf 'Runtime smoke test: FAIL (fatal error in Android error log)\nError log: %s\n' "$log" >>"$report"
  echo "Fatal Android error detected; see $report and $log."
  exit 1
fi
printf 'Runtime smoke test: PASS (launcher stayed alive for 5 seconds)\nError log: %s\n' "$log" >>"$report"
printf 'Limit: this smoke test does not import an APK, verify gameplay/rendering, or exercise touch/audio.\n' >>"$report"
echo "Android launcher smoke test passed."
echo "Report: $report"
echo "Error log: $log"
