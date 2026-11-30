#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
./android/fetch-aar.sh
export GRADLE_USER_HOME="$PWD/target/gradle-home"
mkdir -p "$GRADLE_USER_HOME/init.d"
cp android/kotlin.gradle "$GRADLE_USER_HOME/init.d/rumia.gradle"
exec dx build --android --client-target "${1:-aarch64-linux-android}"
