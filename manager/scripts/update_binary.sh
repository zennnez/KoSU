#!/bin/sh

TMPDIR=/dev/tmp
rm -rf "$TMPDIR"
mkdir -p "$TMPDIR" 2>/dev/null

OUTFD=/proc/self/fd/$2

ui_print() {
  echo -e "ui_print $1\nui_print" >> "$OUTFD"
}

abort() {
  ui_print "- $1"
  exit 1
}

[ -n "$2" ] || abort "Missing OUTFD argument"
[ -f "$3" ] || abort "Missing APK argument"

ARCH="$(getprop ro.product.cpu.abi)"
case "$ARCH" in
  arm64-v8a|armeabi-v7a|x86_64|riscv64) ;;
  *)
    # Fallback: try the first supported ABI from abilist
    for ABI in $(echo "$(getprop ro.product.cpu.abilist)" | tr ',' ' '); do
      case "$ABI" in
        arm64-v8a|armeabi-v7a|x86_64|riscv64)
          ARCH="$ABI"
          break
          ;;
      esac
    done
    ;;
esac

case "$ARCH" in
  arm64-v8a|armeabi-v7a|x86_64|riscv64) ;;
  *) abort "Unsupported architecture: $(getprop ro.product.cpu.abi)" ;;
esac

ui_print "********************************"
ui_print " KazeSU APK flasher"
ui_print "********************************"
ui_print "- Device arch: $ARCH"

ui_print "- Extracting ksud"
unzip -o "$3" "lib/$ARCH/libksud.so" -d "$TMPDIR" >&2 || abort "Failed to extract libksud.so from APK"

KSUD="$TMPDIR/lib/$ARCH/libksud.so"
[ -f "$KSUD" ] || abort "libksud.so not found after extraction"
chmod 755 "$KSUD"

ZIPNAME="$(basename "$3" | tr '[:upper:]' '[:lower:]')"

case "$ZIPNAME" in
  *uninstall*)
    ui_print "- Uninstalling KazeSU (restoring stock boot image)..."
    "$KSUD" boot-restore --flash 2>&1 | while IFS= read -r line; do
      ui_print "$line"
    done
    ;;
  *)
    ui_print "- Installing KazeSU (patching boot image)..."
    "$KSUD" boot-patch --flash 2>&1 | while IFS= read -r line; do
      ui_print "$line"
    done
    ;;
esac

ui_print "- Done"
true
