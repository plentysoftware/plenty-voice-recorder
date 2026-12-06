# Device checks

<testsuite name="org.plentysoftware.recorder.DeviceTest" tests="5" failures="0" errors="0" skipped="0" time="70.672" timestamp="2026-12-06T04:59:03" hostname="localhost">
- <testcase name="waveformFromAFile" classname="org.plentysoftware.recorder.DeviceTest" time="6.188" />
- <testcase name="transcriptionFromStartToFinish" classname="org.plentysoftware.recorder.DeviceTest" time="9.845" />
- <testcase name="everyFormatIsWrittenAndReadBack" classname="org.plentysoftware.recorder.DeviceTest" time="35.478" />
- <testcase name="trimAndCut" classname="org.plentysoftware.recorder.DeviceTest" time="19.157" />
- <testcase name="nativeCodeLoadsAndRefusesANonModel" classname="org.plentysoftware.recorder.DeviceTest" time="0.004" />

## What the emulator said
```
--------- beginning of main
12-06 04:57:53.018 I/TestRunner( 4724): run started: 5 tests
12-06 04:57:53.024 I/TestRunner( 4724): started: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-06 04:57:53.034 I/RecDeviceTest( 4724): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-06 04:57:58.875 I/RecDeviceTest( 4724): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 51157 bytes
12-06 04:57:59.233 I/TestRunner( 4724): finished: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-06 04:57:59.235 I/TestRunner( 4724): started: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-06 04:58:00.000 I/RecDeviceTest( 4724): loading the model
12-06 04:58:00.103 I/RecDeviceTest( 4724): transcribing with the native code
12-06 04:58:02.466 I/RecDeviceTest( 4724): transcribing through the app
12-06 04:58:09.082 I/TestRunner( 4724): finished: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-06 04:58:09.086 I/TestRunner( 4724): started: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-06 04:58:09.106 I/RecDeviceTest( 4724): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-06 04:58:17.733 I/RecDeviceTest( 4724): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 67133 bytes
12-06 04:58:17.784 I/RecDeviceTest( 4724): decoding device-m4a-44100-1.m4a
12-06 04:58:18.796 I/RecDeviceTest( 4724): writing RecSpec(format=M4A, rate=48000, channels=2, quality=high)
12-06 04:58:25.019 I/RecDeviceTest( 4724): wrote RecSpec(format=M4A, rate=48000, channels=2, quality=high): 98976 bytes
12-06 04:58:25.027 I/RecDeviceTest( 4724): decoding device-m4a-48000-2.m4a
12-06 04:58:25.179 I/RecDeviceTest( 4724): writing RecSpec(format=M4A, rate=8000, channels=1, quality=standard)
12-06 04:58:30.403 I/RecDeviceTest( 4724): wrote RecSpec(format=M4A, rate=8000, channels=1, quality=standard): 27040 bytes
12-06 04:58:30.413 I/RecDeviceTest( 4724): decoding device-m4a-8000-1.m4a
12-06 04:58:30.519 I/RecDeviceTest( 4724): writing RecSpec(format=WAV, rate=48000, channels=2, quality=high)
12-06 04:58:30.626 I/RecDeviceTest( 4724): wrote RecSpec(format=WAV, rate=48000, channels=2, quality=high): 768044 bytes
12-06 04:58:30.640 I/RecDeviceTest( 4724): decoding device-wav-48000-2.wav
12-06 04:58:30.732 I/RecDeviceTest( 4724): writing RecSpec(format=WAV, rate=16000, channels=1, quality=high)
12-06 04:58:30.765 I/RecDeviceTest( 4724): wrote RecSpec(format=WAV, rate=16000, channels=1, quality=high): 128044 bytes
12-06 04:58:30.807 I/RecDeviceTest( 4724): decoding device-wav-16000-1.wav
12-06 04:58:30.854 I/RecDeviceTest( 4724): writing RecSpec(format=FLAC, rate=44100, channels=2, quality=high)
12-06 04:58:32.096 I/RecDeviceTest( 4724): wrote RecSpec(format=FLAC, rate=44100, channels=2, quality=high): 65692 bytes
12-06 04:58:32.108 I/RecDeviceTest( 4724): decoding device-flac-44100-2.flac
12-06 04:58:32.169 I/RecDeviceTest( 4724): writing RecSpec(format=FLAC, rate=22050, channels=1, quality=high)
12-06 04:58:32.297 I/RecDeviceTest( 4724): wrote RecSpec(format=FLAC, rate=22050, channels=1, quality=high): 40995 bytes
12-06 04:58:32.311 I/RecDeviceTest( 4724): decoding device-flac-22050-1.flac
12-06 04:58:32.372 I/RecDeviceTest( 4724): writing RecSpec(format=MP3, rate=44100, channels=2, quality=high)
12-06 04:58:32.483 I/RecDeviceTest( 4724): wrote RecSpec(format=MP3, rate=44100, channels=2, quality=high): 97175 bytes
12-06 04:58:32.489 I/RecDeviceTest( 4724): decoding device-mp3-44100-2.mp3
12-06 04:58:32.617 I/RecDeviceTest( 4724): writing RecSpec(format=MP3, rate=8000, channels=1, quality=standard)
12-06 04:58:32.630 I/RecDeviceTest( 4724): wrote RecSpec(format=MP3, rate=8000, channels=1, quality=standard): 33408 bytes
12-06 04:58:32.635 I/RecDeviceTest( 4724): decoding device-mp3-8000-1.mp3
12-06 04:58:32.824 I/RecDeviceTest( 4724): writing RecSpec(format=MP3, rate=32000, channels=1, quality=high)
12-06 04:58:32.916 I/RecDeviceTest( 4724): wrote RecSpec(format=MP3, rate=32000, channels=1, quality=high): 65088 bytes
12-06 04:58:32.928 I/RecDeviceTest( 4724): decoding device-mp3-32000-1.mp3
12-06 04:58:33.063 I/RecDeviceTest( 4724): writing RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high)
12-06 04:58:38.669 I/RecDeviceTest( 4724): wrote RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high): 15432 bytes
12-06 04:58:38.690 I/RecDeviceTest( 4724): decoding device-3gp-48000-2.3gp
12-06 04:58:38.872 I/RecDeviceTest( 4724): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-06 04:58:44.479 I/RecDeviceTest( 4724): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 15432 bytes
12-06 04:58:44.485 I/RecDeviceTest( 4724): decoding device-3gp-44100-1.3gp
12-06 04:58:44.566 I/TestRunner( 4724): finished: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-06 04:58:44.570 I/TestRunner( 4724): started: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-06 04:58:44.573 I/RecDeviceTest( 4724): writing RecSpec(format=WAV, rate=44100, channels=1, quality=high)
12-06 04:58:44.614 I/RecDeviceTest( 4724): wrote RecSpec(format=WAV, rate=44100, channels=1, quality=high): 529244 bytes
12-06 04:58:44.614 I/RecDeviceTest( 4724): cutting WAV
12-06 04:58:44.669 I/RecDeviceTest( 4724): decoding cut.wav
12-06 04:58:44.733 I/RecDeviceTest( 4724): decoding trim.wav
12-06 04:58:44.769 I/RecDeviceTest( 4724): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-06 04:58:44.946 I/RecDeviceTest( 4724): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 99083 bytes
12-06 04:58:44.946 I/RecDeviceTest( 4724): cutting M4A
12-06 04:58:50.562 I/RecDeviceTest( 4724): decoding cut.m4a
12-06 04:58:56.462 I/RecDeviceTest( 4724): decoding trim.m4a
12-06 04:58:56.581 I/RecDeviceTest( 4724): writing RecSpec(format=FLAC, rate=44100, channels=1, quality=high)
12-06 04:58:56.850 I/RecDeviceTest( 4724): wrote RecSpec(format=FLAC, rate=44100, channels=1, quality=high): 98293 bytes
12-06 04:58:56.851 I/RecDeviceTest( 4724): cutting FLAC
12-06 04:58:57.088 I/RecDeviceTest( 4724): decoding cut.flac
12-06 04:58:57.295 I/RecDeviceTest( 4724): decoding trim.flac
12-06 04:58:57.328 I/RecDeviceTest( 4724): writing RecSpec(format=MP3, rate=44100, channels=1, quality=high)
12-06 04:58:57.389 I/RecDeviceTest( 4724): wrote RecSpec(format=MP3, rate=44100, channels=1, quality=high): 96548 bytes
12-06 04:58:57.389 I/RecDeviceTest( 4724): cutting MP3
12-06 04:58:57.564 I/RecDeviceTest( 4724): decoding cut.mp3
12-06 04:58:57.826 I/RecDeviceTest( 4724): decoding trim.mp3
12-06 04:58:57.877 I/RecDeviceTest( 4724): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-06 04:58:58.094 I/RecDeviceTest( 4724): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 21532 bytes
12-06 04:58:58.094 I/RecDeviceTest( 4724): cutting THREE_GP
12-06 04:58:58.346 I/RecDeviceTest( 4724): decoding cut.3gp
12-06 04:59:03.671 I/RecDeviceTest( 4724): decoding trim.3gp
12-06 04:59:03.727 I/TestRunner( 4724): finished: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-06 04:59:03.729 I/TestRunner( 4724): started: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-06 04:59:03.733 I/TestRunner( 4724): finished: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-06 04:59:03.735 I/TestRunner( 4724): run finished: 5 tests, 0 failed, 0 ignored
```
