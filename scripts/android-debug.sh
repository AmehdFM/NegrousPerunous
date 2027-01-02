#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
root="$PWD"
sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:?Set ANDROID_HOME}}"
ndk="${ANDROID_NDK_HOME:-$sdk/ndk/27.2.12479018}"
tools="$sdk/build-tools/35.0.0"
llvm="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
platform="$sdk/platforms/android-35/android.jar"
target="aarch64-linux-android"
out="$root/target/apk"
apk="$out/NegrousPerunous-debug.apk"
key="${ANDROID_USER_HOME:-$HOME/.android}/negrous-debug.keystore"

for file in "$tools"/{aapt2,apksigner,zipalign} "$platform" "$llvm"/{aarch64-linux-android28-clang,llvm-ar,llvm-strip}; do
    test -f "$file" || { echo "Missing $file" >&2; exit 1; }
done
export CC_aarch64_linux_android="$llvm/aarch64-linux-android28-clang"
export AR_aarch64_linux_android="$llvm/llvm-ar"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$CC_aarch64_linux_android"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
cargo build --locked --lib --features client --target "$target" --target-dir "$root/target"

mkdir -p "$out/lib/arm64-v8a" "$(dirname "$key")"
"$llvm/llvm-strip" --strip-unneeded "$root/target/$target/debug/libnegrous_perunous.so" -o "$out/lib/arm64-v8a/libnegrous_perunous.so"
readelf --dyn-syms --wide "$out/lib/arm64-v8a/libnegrous_perunous.so" | grep -E " ANativeActivity_onCreate$"
args=()
if [[ -d assets ]]; then args+=(-A "$root/assets"); fi
"$tools/aapt2" link -I "$platform" --manifest android/AndroidManifest.xml "${args[@]}" -o "$out/unsigned.apk"
(cd "$out" && zip -q -0 unsigned.apk lib/arm64-v8a/libnegrous_perunous.so)
rm "$out/lib/arm64-v8a/libnegrous_perunous.so"
"$tools/zipalign" -f -P 16 4 "$out/unsigned.apk" "$out/aligned.apk"
rm "$out/unsigned.apk"
if [[ ! -f "$key" ]]; then
    keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias androiddebugkey -keyalg RSA -keysize 2048 -validity 10000 -dname "CN=Android Debug"
fi
"$tools/apksigner" sign --ks "$key" --ks-pass pass:android --out "$apk" "$out/aligned.apk"
rm "$out/aligned.apk"
"$tools/apksigner" verify --verbose "$apk"
"$tools/zipalign" -c -P 16 4 "$apk"
"$tools/aapt2" dump badging "$apk"
echo "$apk"
