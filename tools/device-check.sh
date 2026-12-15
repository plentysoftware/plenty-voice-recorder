#!/usr/bin/env bash
# Runs test programs built for Android on the emulator (device.yml): each one is copied to /data/local/tmp/plenty and
# run there, with the NDK's libc++ beside it, a folder for its temporary files, and FUTO's English-39 and whisper.cpp's
# JFK sample for plenty-transcribe's whisper test. Everything a test prints goes to device-tests.log.
# Usage: tools/device-check.sh <file listing the test programs> <libc++_shared.so> <model> <clip>
set -u
[ -s "$1" ] || { echo "No test programs to run"; exit 1; }
list="$1"; cxx="$2"; model="$3"; clip="$4"
d=/data/local/tmp/plenty
adb shell "rm -rf $d && mkdir -p $d/tmp" || exit 1
adb push "$cxx" "$d/" > /dev/null || exit 1
adb push "$model" "$d/english-39.bin" > /dev/null || exit 1
adb push "$clip" "$d/jfk.wav" > /dev/null || exit 1
failed=0
: > device-tests.log
while read -r bin; do
  [ -n "$bin" ] || continue
  name=$(basename "$bin")
  adb push "$bin" "$d/$name" > /dev/null < /dev/null || { echo "- $name: couldn't be copied" >> device-tests.log; failed=1; continue; }
  {
    echo "### $name"
    echo '```'
  } >> device-tests.log
  # adb reads standard input: without </dev/null it would eat the rest of the list. Tried twice: a just-started
  # emulator sometimes can't start the shell ("fork failed")
  for try in 1 2; do
    adb shell "cd $d && chmod 755 ./$name && TMPDIR=$d/tmp LD_LIBRARY_PATH=$d PLENTY_WHISPER_MODEL=$d/english-39.bin PLENTY_WHISPER_CLIP=$d/jfk.wav ./$name --test-threads=1 --nocapture; echo \"exit \$?\"" > out.txt 2>&1 < /dev/null
    grep -q "fork failed" out.txt || break
    sleep 10
  done
  cat out.txt >> device-tests.log
  echo '```' >> device-tests.log
  # adb shell doesn't pass the program's exit status on every Android: the program says it
  grep -q "^exit 0" out.txt || { echo "- FAILED: $name" >> device-tests.log; failed=1; }
  adb shell "rm -f $d/$name" < /dev/null
done < "$list"
exit $failed
