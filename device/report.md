# Device checks

<testsuite name="org.plentysoftware.recorder.DeviceTest" tests="5" failures="0" errors="0" skipped="0" time="59.250" timestamp="2026-12-05T17:23:58" hostname="localhost">
- <testcase name="waveformFromAFile" classname="org.plentysoftware.recorder.DeviceTest" time="5.851" />
- <testcase name="transcriptionFromStartToFinish" classname="org.plentysoftware.recorder.DeviceTest" time="12.581" />
- <testcase name="everyFormatIsWrittenAndReadBack" classname="org.plentysoftware.recorder.DeviceTest" time="14.604" />
- <testcase name="trimAndCut" classname="org.plentysoftware.recorder.DeviceTest" time="26.211" />
- <testcase name="nativeCodeLoadsAndRefusesANonModel" classname="org.plentysoftware.recorder.DeviceTest" time="0.003" />

## What the emulator said
```
--------- beginning of main
12-05 17:22:58.943 I/TestRunner( 4704): run started: 5 tests
12-05 17:22:58.945 I/TestRunner( 4704): started: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-05 17:22:58.951 I/RecDeviceTest( 4704): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 17:23:04.550 I/RecDeviceTest( 4704): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 51157 bytes
12-05 17:23:04.811 I/TestRunner( 4704): finished: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:04.813 I/TestRunner( 4704): started: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:05.449 I/RecDeviceTest( 4704): loading the model
12-05 17:23:05.548 I/RecDeviceTest( 4704): transcribing with the native code
12-05 17:23:07.794 I/RecDeviceTest( 4704): transcribing through the app
12-05 17:23:17.395 I/TestRunner( 4704): finished: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:17.408 I/TestRunner( 4704): started: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:17.411 I/RecDeviceTest( 4704): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 17:23:17.586 I/RecDeviceTest( 4704): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 67133 bytes
12-05 17:23:17.629 I/RecDeviceTest( 4704): decoding device-m4a-44100-1.m4a
12-05 17:23:17.869 I/RecDeviceTest( 4704): writing RecSpec(format=M4A, rate=48000, channels=2, quality=high)
12-05 17:23:24.168 I/RecDeviceTest( 4704): wrote RecSpec(format=M4A, rate=48000, channels=2, quality=high): 98976 bytes
12-05 17:23:24.259 I/RecDeviceTest( 4704): decoding device-m4a-48000-2.m4a
12-05 17:23:24.630 I/RecDeviceTest( 4704): writing RecSpec(format=M4A, rate=8000, channels=1, quality=standard)
12-05 17:23:30.138 I/RecDeviceTest( 4704): wrote RecSpec(format=M4A, rate=8000, channels=1, quality=standard): 27040 bytes
12-05 17:23:30.144 I/RecDeviceTest( 4704): decoding device-m4a-8000-1.m4a
12-05 17:23:30.210 I/RecDeviceTest( 4704): writing RecSpec(format=WAV, rate=48000, channels=2, quality=high)
12-05 17:23:30.261 I/RecDeviceTest( 4704): wrote RecSpec(format=WAV, rate=48000, channels=2, quality=high): 768044 bytes
12-05 17:23:30.268 I/RecDeviceTest( 4704): decoding device-wav-48000-2.wav
12-05 17:23:30.297 I/RecDeviceTest( 4704): writing RecSpec(format=WAV, rate=16000, channels=1, quality=high)
12-05 17:23:30.306 I/RecDeviceTest( 4704): wrote RecSpec(format=WAV, rate=16000, channels=1, quality=high): 128044 bytes
12-05 17:23:30.313 I/RecDeviceTest( 4704): decoding device-wav-16000-1.wav
12-05 17:23:30.331 I/RecDeviceTest( 4704): writing RecSpec(format=FLAC, rate=44100, channels=2, quality=high)
12-05 17:23:30.951 I/RecDeviceTest( 4704): wrote RecSpec(format=FLAC, rate=44100, channels=2, quality=high): 65692 bytes
12-05 17:23:30.956 I/RecDeviceTest( 4704): decoding device-flac-44100-2.flac
12-05 17:23:30.987 I/RecDeviceTest( 4704): writing RecSpec(format=FLAC, rate=22050, channels=1, quality=high)
12-05 17:23:31.069 I/RecDeviceTest( 4704): wrote RecSpec(format=FLAC, rate=22050, channels=1, quality=high): 40995 bytes
12-05 17:23:31.073 I/RecDeviceTest( 4704): decoding device-flac-22050-1.flac
12-05 17:23:31.093 I/RecDeviceTest( 4704): writing RecSpec(format=MP3, rate=44100, channels=2, quality=high)
12-05 17:23:31.157 I/RecDeviceTest( 4704): wrote RecSpec(format=MP3, rate=44100, channels=2, quality=high): 97175 bytes
12-05 17:23:31.161 I/RecDeviceTest( 4704): decoding device-mp3-44100-2.mp3
12-05 17:23:31.237 I/RecDeviceTest( 4704): writing RecSpec(format=MP3, rate=8000, channels=1, quality=standard)
12-05 17:23:31.248 I/RecDeviceTest( 4704): wrote RecSpec(format=MP3, rate=8000, channels=1, quality=standard): 33408 bytes
12-05 17:23:31.251 I/RecDeviceTest( 4704): decoding device-mp3-8000-1.mp3
12-05 17:23:31.279 I/RecDeviceTest( 4704): writing RecSpec(format=MP3, rate=32000, channels=1, quality=high)
12-05 17:23:31.306 I/RecDeviceTest( 4704): wrote RecSpec(format=MP3, rate=32000, channels=1, quality=high): 65088 bytes
12-05 17:23:31.310 I/RecDeviceTest( 4704): decoding device-mp3-32000-1.mp3
12-05 17:23:31.372 I/RecDeviceTest( 4704): writing RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high)
12-05 17:23:31.600 I/RecDeviceTest( 4704): wrote RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high): 15432 bytes
12-05 17:23:31.606 I/RecDeviceTest( 4704): decoding device-3gp-48000-2.3gp
12-05 17:23:31.656 I/RecDeviceTest( 4704): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-05 17:23:31.935 I/RecDeviceTest( 4704): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 15432 bytes
12-05 17:23:31.939 I/RecDeviceTest( 4704): decoding device-3gp-44100-1.3gp
12-05 17:23:32.013 I/TestRunner( 4704): finished: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:32.014 I/TestRunner( 4704): started: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:32.017 I/RecDeviceTest( 4704): writing RecSpec(format=WAV, rate=44100, channels=1, quality=high)
12-05 17:23:32.051 I/RecDeviceTest( 4704): wrote RecSpec(format=WAV, rate=44100, channels=1, quality=high): 529244 bytes
12-05 17:23:32.051 I/RecDeviceTest( 4704): cutting WAV
12-05 17:23:32.098 I/RecDeviceTest( 4704): decoding cut.wav
12-05 17:23:32.162 I/RecDeviceTest( 4704): decoding trim.wav
12-05 17:23:32.179 I/RecDeviceTest( 4704): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 17:23:37.476 I/RecDeviceTest( 4704): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 99083 bytes
12-05 17:23:37.476 I/RecDeviceTest( 4704): cutting M4A
12-05 17:23:42.988 I/RecDeviceTest( 4704): decoding cut.m4a
12-05 17:23:50.099 I/RecDeviceTest( 4704): decoding trim.m4a
12-05 17:23:50.261 I/RecDeviceTest( 4704): writing RecSpec(format=FLAC, rate=44100, channels=1, quality=high)
12-05 17:23:50.615 I/RecDeviceTest( 4704): wrote RecSpec(format=FLAC, rate=44100, channels=1, quality=high): 98293 bytes
12-05 17:23:50.615 I/RecDeviceTest( 4704): cutting FLAC
12-05 17:23:51.217 I/RecDeviceTest( 4704): decoding cut.flac
12-05 17:23:51.444 I/RecDeviceTest( 4704): decoding trim.flac
12-05 17:23:51.487 I/RecDeviceTest( 4704): writing RecSpec(format=MP3, rate=44100, channels=1, quality=high)
12-05 17:23:51.639 I/RecDeviceTest( 4704): wrote RecSpec(format=MP3, rate=44100, channels=1, quality=high): 96548 bytes
12-05 17:23:51.639 I/RecDeviceTest( 4704): cutting MP3
12-05 17:23:52.000 I/RecDeviceTest( 4704): decoding cut.mp3
12-05 17:23:52.485 I/RecDeviceTest( 4704): decoding trim.mp3
12-05 17:23:52.540 I/RecDeviceTest( 4704): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-05 17:23:52.763 I/RecDeviceTest( 4704): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 21532 bytes
12-05 17:23:52.763 I/RecDeviceTest( 4704): cutting THREE_GP
12-05 17:23:52.902 I/RecDeviceTest( 4704): decoding cut.3gp
12-05 17:23:58.188 I/RecDeviceTest( 4704): decoding trim.3gp
12-05 17:23:58.226 I/TestRunner( 4704): finished: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:58.228 I/TestRunner( 4704): started: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:58.231 I/TestRunner( 4704): finished: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-05 17:23:58.233 I/TestRunner( 4704): run finished: 5 tests, 0 failed, 0 ignored
```
