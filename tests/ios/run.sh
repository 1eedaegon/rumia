#!/bin/sh
# Run against an existing booted iPhone simulator, identified by UDID.
set -eu
device=${1:?Pass the UDID of a booted iPhone simulator}
root=$(cd "$(dirname "$0")/../.." && pwd)
case $(uname -m) in
  arm64) triple=aarch64-apple-ios-sim ;;
  x86_64) triple=x86_64-apple-ios ;;
  *) echo "Unsupported simulator architecture" >&2; exit 1 ;;
esac
cd "$root/examples/mobile"
export IPHONEOS_DEPLOYMENT_TARGET=16.2
dx build --ios --client-target "$triple"
app="target/dx/$triple/debug/ios/RumiaDelivery.app"
ios/embed-simulator-widget.sh "$app"
xcrun simctl install "$device" "$app"
cd "$root"
xcodegen generate --spec tests/ios/project.yml --quiet
# Not quiet: a failed run then says which step of the delivery did not come, and what the screen had.
xcodebuild -project tests/ios/DeliveryTests.xcodeproj -scheme DeliveryTests \
  -destination "platform=iOS Simulator,id=$device" -parallel-testing-enabled NO \
  -derivedDataPath target/ui-tests CODE_SIGNING_ALLOWED=NO test
