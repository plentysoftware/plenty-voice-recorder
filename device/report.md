# Device checks

<testsuite name="org.plentysoftware.recorder.DeviceTest" tests="5" failures="0" errors="0" skipped="0" time="61.759" timestamp="2026-12-13T23:30:14" hostname="localhost">
- <testcase name="waveformFromAFile" classname="org.plentysoftware.recorder.DeviceTest" time="7.182" />
- <testcase name="transcriptionFromStartToFinish" classname="org.plentysoftware.recorder.DeviceTest" time="8.571" />
- <testcase name="everyFormatIsWrittenAndReadBack" classname="org.plentysoftware.recorder.DeviceTest" time="17.958" />
- <testcase name="trimAndCut" classname="org.plentysoftware.recorder.DeviceTest" time="28.046" />
- <testcase name="nativeCodeLoadsAndRefusesANonModel" classname="org.plentysoftware.recorder.DeviceTest" time="0.002" />

## What the emulator said
```
--------- beginning of main
12-13 23:29:12.216 I/TestRunner( 4767): run started: 5 tests
12-13 23:29:12.217 I/TestRunner( 4767): started: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-13 23:29:12.220 I/RecDeviceTest( 4767): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-13 23:29:17.581 I/RecDeviceTest( 4767): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 51157 bytes
12-13 23:29:19.404 I/TestRunner( 4767): finished: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-13 23:29:19.414 I/TestRunner( 4767): started: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-13 23:29:21.335 I/RecDeviceTest( 4767): loading the model
12-13 23:29:21.409 I/RecDeviceTest( 4767): transcribing with the native code
12-13 23:29:23.970 I/RecDeviceTest( 4767): transcribing through the app
12-13 23:29:27.986 I/TestRunner( 4767): finished: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-13 23:29:27.987 I/TestRunner( 4767): started: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-13 23:29:27.990 I/RecDeviceTest( 4767): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-13 23:29:33.575 I/RecDeviceTest( 4767): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 67133 bytes
12-13 23:29:33.657 I/RecDeviceTest( 4767): decoding device-m4a-44100-1.m4a
12-13 23:29:33.747 I/RecDeviceTest( 4767): writing RecSpec(format=M4A, rate=48000, channels=2, quality=high)
12-13 23:29:39.104 I/RecDeviceTest( 4767): wrote RecSpec(format=M4A, rate=48000, channels=2, quality=high): 98976 bytes
12-13 23:29:39.134 I/RecDeviceTest( 4767): decoding device-m4a-48000-2.m4a
12-13 23:29:39.418 I/RecDeviceTest( 4767): writing RecSpec(format=M4A, rate=8000, channels=1, quality=standard)
12-13 23:29:44.822 I/RecDeviceTest( 4767): wrote RecSpec(format=M4A, rate=8000, channels=1, quality=standard): 27040 bytes
12-13 23:29:44.831 I/RecDeviceTest( 4767): decoding device-m4a-8000-1.m4a
12-13 23:29:44.896 I/RecDeviceTest( 4767): writing RecSpec(format=WAV, rate=48000, channels=2, quality=high)
12-13 23:29:44.936 I/RecDeviceTest( 4767): wrote RecSpec(format=WAV, rate=48000, channels=2, quality=high): 768044 bytes
12-13 23:29:44.943 I/RecDeviceTest( 4767): decoding device-wav-48000-2.wav
12-13 23:29:44.961 I/RecDeviceTest( 4767): writing RecSpec(format=WAV, rate=16000, channels=1, quality=high)
12-13 23:29:44.966 I/RecDeviceTest( 4767): wrote RecSpec(format=WAV, rate=16000, channels=1, quality=high): 128044 bytes
12-13 23:29:44.974 I/RecDeviceTest( 4767): decoding device-wav-16000-1.wav
12-13 23:29:44.990 I/RecDeviceTest( 4767): writing RecSpec(format=FLAC, rate=44100, channels=2, quality=high)
12-13 23:29:45.336 I/RecDeviceTest( 4767): wrote RecSpec(format=FLAC, rate=44100, channels=2, quality=high): 65692 bytes
12-13 23:29:45.342 I/RecDeviceTest( 4767): decoding device-flac-44100-2.flac
12-13 23:29:45.365 I/RecDeviceTest( 4767): writing RecSpec(format=FLAC, rate=22050, channels=1, quality=high)
12-13 23:29:45.410 I/RecDeviceTest( 4767): wrote RecSpec(format=FLAC, rate=22050, channels=1, quality=high): 40995 bytes
12-13 23:29:45.414 I/RecDeviceTest( 4767): decoding device-flac-22050-1.flac
12-13 23:29:45.429 I/RecDeviceTest( 4767): writing RecSpec(format=MP3, rate=44100, channels=2, quality=high)
12-13 23:29:45.467 I/RecDeviceTest( 4767): wrote RecSpec(format=MP3, rate=44100, channels=2, quality=high): 97175 bytes
12-13 23:29:45.470 I/RecDeviceTest( 4767): decoding device-mp3-44100-2.mp3
12-13 23:29:45.555 I/RecDeviceTest( 4767): writing RecSpec(format=MP3, rate=8000, channels=1, quality=standard)
12-13 23:29:45.562 I/RecDeviceTest( 4767): wrote RecSpec(format=MP3, rate=8000, channels=1, quality=standard): 33408 bytes
12-13 23:29:45.566 I/RecDeviceTest( 4767): decoding device-mp3-8000-1.mp3
12-13 23:29:45.592 I/RecDeviceTest( 4767): writing RecSpec(format=MP3, rate=32000, channels=1, quality=high)
12-13 23:29:45.609 I/RecDeviceTest( 4767): wrote RecSpec(format=MP3, rate=32000, channels=1, quality=high): 65088 bytes
12-13 23:29:45.611 I/RecDeviceTest( 4767): decoding device-mp3-32000-1.mp3
12-13 23:29:45.645 I/RecDeviceTest( 4767): writing RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high)
12-13 23:29:45.783 I/RecDeviceTest( 4767): wrote RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high): 15432 bytes
12-13 23:29:45.786 I/RecDeviceTest( 4767): decoding device-3gp-48000-2.3gp
12-13 23:29:45.825 I/RecDeviceTest( 4767): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-13 23:29:45.914 I/RecDeviceTest( 4767): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 15432 bytes
12-13 23:29:45.917 I/RecDeviceTest( 4767): decoding device-3gp-44100-1.3gp
12-13 23:29:45.945 I/TestRunner( 4767): finished: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-13 23:29:45.946 I/TestRunner( 4767): started: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-13 23:29:45.949 I/RecDeviceTest( 4767): writing RecSpec(format=WAV, rate=44100, channels=1, quality=high)
12-13 23:29:45.968 I/RecDeviceTest( 4767): wrote RecSpec(format=WAV, rate=44100, channels=1, quality=high): 529244 bytes
12-13 23:29:45.968 I/RecDeviceTest( 4767): cutting WAV
12-13 23:29:45.996 I/RecDeviceTest( 4767): decoding cut.wav
12-13 23:29:46.028 I/RecDeviceTest( 4767): decoding trim.wav
12-13 23:29:46.042 I/RecDeviceTest( 4767): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-13 23:29:51.234 I/RecDeviceTest( 4767): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 99083 bytes
12-13 23:29:51.234 I/RecDeviceTest( 4767): cutting M4A
12-13 23:29:51.401 I/RecDeviceTest( 4767): decoding cut.m4a
12-13 23:29:56.800 I/RecDeviceTest( 4767): decoding trim.m4a
12-13 23:29:56.920 I/RecDeviceTest( 4767): writing RecSpec(format=FLAC, rate=44100, channels=1, quality=high)
12-13 23:29:57.271 I/RecDeviceTest( 4767): wrote RecSpec(format=FLAC, rate=44100, channels=1, quality=high): 98293 bytes
12-13 23:29:57.271 I/RecDeviceTest( 4767): cutting FLAC
12-13 23:29:57.512 I/RecDeviceTest( 4767): decoding cut.flac
12-13 23:29:57.712 I/RecDeviceTest( 4767): decoding trim.flac
12-13 23:29:57.740 I/RecDeviceTest( 4767): writing RecSpec(format=MP3, rate=44100, channels=1, quality=high)
12-13 23:29:57.798 I/RecDeviceTest( 4767): wrote RecSpec(format=MP3, rate=44100, channels=1, quality=high): 96548 bytes
12-13 23:29:57.799 I/RecDeviceTest( 4767): cutting MP3
12-13 23:29:57.974 I/RecDeviceTest( 4767): decoding cut.mp3
12-13 23:29:58.204 I/RecDeviceTest( 4767): decoding trim.mp3
12-13 23:29:58.269 I/RecDeviceTest( 4767): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-13 23:30:03.569 I/RecDeviceTest( 4767): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 21532 bytes
12-13 23:30:03.569 I/RecDeviceTest( 4767): cutting THREE_GP
12-13 23:30:08.759 I/RecDeviceTest( 4767): decoding cut.3gp
12-13 23:30:13.970 I/RecDeviceTest( 4767): decoding trim.3gp
12-13 23:30:13.993 I/TestRunner( 4767): finished: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-13 23:30:13.995 I/TestRunner( 4767): started: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-13 23:30:13.997 I/TestRunner( 4767): finished: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-13 23:30:13.998 I/TestRunner( 4767): run finished: 5 tests, 0 failed, 0 ignored
```
