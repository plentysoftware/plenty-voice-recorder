# Device checks

<testsuite name="org.plentysoftware.recorder.DeviceTest" tests="5" failures="0" errors="0" skipped="0" time="70.673" timestamp="2026-12-05T17:12:11" hostname="localhost">
- <testcase name="waveformFromAFile" classname="org.plentysoftware.recorder.DeviceTest" time="5.858" />
- <testcase name="transcriptionFromStartToFinish" classname="org.plentysoftware.recorder.DeviceTest" time="10.094" />
- <testcase name="everyFormatIsWrittenAndReadBack" classname="org.plentysoftware.recorder.DeviceTest" time="31.369" />
- <testcase name="trimAndCut" classname="org.plentysoftware.recorder.DeviceTest" time="23.350" />
- <testcase name="nativeCodeLoadsAndRefusesANonModel" classname="org.plentysoftware.recorder.DeviceTest" time="0.002" />

## What the emulator said
```
--------- beginning of main
12-05 17:11:00.350 I/TestRunner( 4678): run started: 5 tests
12-05 17:11:00.353 I/TestRunner( 4678): started: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-05 17:11:00.358 I/RecDeviceTest( 4678): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 17:11:06.081 I/RecDeviceTest( 4678): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 51157 bytes
12-05 17:11:06.217 I/TestRunner( 4678): finished: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-05 17:11:06.219 I/TestRunner( 4678): started: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-05 17:11:06.907 I/RecDeviceTest( 4678): loading the model
12-05 17:11:07.011 I/RecDeviceTest( 4678): transcribing with the native code
12-05 17:11:08.780 I/RecDeviceTest( 4678): transcribing through the app
12-05 17:11:16.317 I/TestRunner( 4678): finished: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-05 17:11:16.320 I/TestRunner( 4678): started: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-05 17:11:16.330 I/RecDeviceTest( 4678): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 17:11:21.821 I/RecDeviceTest( 4678): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 67133 bytes
12-05 17:11:21.830 I/RecDeviceTest( 4678): decoding device-m4a-44100-1.m4a
12-05 17:11:21.940 I/RecDeviceTest( 4678): writing RecSpec(format=M4A, rate=48000, channels=2, quality=high)
12-05 17:11:27.199 I/RecDeviceTest( 4678): wrote RecSpec(format=M4A, rate=48000, channels=2, quality=high): 98976 bytes
12-05 17:11:27.207 I/RecDeviceTest( 4678): decoding device-m4a-48000-2.m4a
12-05 17:11:27.327 I/RecDeviceTest( 4678): writing RecSpec(format=M4A, rate=8000, channels=1, quality=standard)
12-05 17:11:32.510 I/RecDeviceTest( 4678): wrote RecSpec(format=M4A, rate=8000, channels=1, quality=standard): 27040 bytes
12-05 17:11:32.516 I/RecDeviceTest( 4678): decoding device-m4a-8000-1.m4a
12-05 17:11:32.563 I/RecDeviceTest( 4678): writing RecSpec(format=WAV, rate=48000, channels=2, quality=high)
12-05 17:11:32.604 I/RecDeviceTest( 4678): wrote RecSpec(format=WAV, rate=48000, channels=2, quality=high): 768044 bytes
12-05 17:11:32.615 I/RecDeviceTest( 4678): decoding device-wav-48000-2.wav
12-05 17:11:32.647 I/RecDeviceTest( 4678): writing RecSpec(format=WAV, rate=16000, channels=1, quality=high)
12-05 17:11:32.654 I/RecDeviceTest( 4678): wrote RecSpec(format=WAV, rate=16000, channels=1, quality=high): 128044 bytes
12-05 17:11:32.660 I/RecDeviceTest( 4678): decoding device-wav-16000-1.wav
12-05 17:11:32.674 I/RecDeviceTest( 4678): writing RecSpec(format=FLAC, rate=44100, channels=2, quality=high)
12-05 17:11:33.241 I/RecDeviceTest( 4678): wrote RecSpec(format=FLAC, rate=44100, channels=2, quality=high): 65692 bytes
12-05 17:11:33.254 I/RecDeviceTest( 4678): decoding device-flac-44100-2.flac
12-05 17:11:33.397 I/RecDeviceTest( 4678): writing RecSpec(format=FLAC, rate=22050, channels=1, quality=high)
12-05 17:11:33.629 I/RecDeviceTest( 4678): wrote RecSpec(format=FLAC, rate=22050, channels=1, quality=high): 40995 bytes
12-05 17:11:33.640 I/RecDeviceTest( 4678): decoding device-flac-22050-1.flac
12-05 17:11:33.746 I/RecDeviceTest( 4678): writing RecSpec(format=MP3, rate=44100, channels=2, quality=high)
12-05 17:11:34.037 I/RecDeviceTest( 4678): wrote RecSpec(format=MP3, rate=44100, channels=2, quality=high): 97175 bytes
12-05 17:11:34.089 I/RecDeviceTest( 4678): decoding device-mp3-44100-2.mp3
12-05 17:11:34.422 I/RecDeviceTest( 4678): writing RecSpec(format=MP3, rate=8000, channels=1, quality=standard)
12-05 17:11:34.440 I/RecDeviceTest( 4678): wrote RecSpec(format=MP3, rate=8000, channels=1, quality=standard): 33408 bytes
12-05 17:11:34.450 I/RecDeviceTest( 4678): decoding device-mp3-8000-1.mp3
12-05 17:11:34.790 I/RecDeviceTest( 4678): writing RecSpec(format=MP3, rate=32000, channels=1, quality=high)
12-05 17:11:35.004 I/RecDeviceTest( 4678): wrote RecSpec(format=MP3, rate=32000, channels=1, quality=high): 65088 bytes
12-05 17:11:35.076 I/RecDeviceTest( 4678): decoding device-mp3-32000-1.mp3
12-05 17:11:35.376 I/RecDeviceTest( 4678): writing RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high)
12-05 17:11:41.759 I/RecDeviceTest( 4678): wrote RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high): 15432 bytes
12-05 17:11:41.791 I/RecDeviceTest( 4678): decoding device-3gp-48000-2.3gp
12-05 17:11:42.126 I/RecDeviceTest( 4678): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-05 17:11:47.640 I/RecDeviceTest( 4678): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 15432 bytes
12-05 17:11:47.647 I/RecDeviceTest( 4678): decoding device-3gp-44100-1.3gp
12-05 17:11:47.688 I/TestRunner( 4678): finished: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-05 17:11:47.689 I/TestRunner( 4678): started: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-05 17:11:47.691 I/RecDeviceTest( 4678): writing RecSpec(format=WAV, rate=44100, channels=1, quality=high)
12-05 17:11:47.713 I/RecDeviceTest( 4678): wrote RecSpec(format=WAV, rate=44100, channels=1, quality=high): 529244 bytes
12-05 17:11:47.714 I/RecDeviceTest( 4678): cutting WAV
12-05 17:11:47.766 I/RecDeviceTest( 4678): decoding cut.wav
12-05 17:11:47.817 I/RecDeviceTest( 4678): decoding trim.wav
12-05 17:11:47.840 I/RecDeviceTest( 4678): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 17:11:53.173 I/RecDeviceTest( 4678): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 99083 bytes
12-05 17:11:53.173 I/RecDeviceTest( 4678): cutting M4A
12-05 17:11:58.678 I/RecDeviceTest( 4678): decoding cut.m4a
12-05 17:11:58.983 I/RecDeviceTest( 4678): decoding trim.m4a
12-05 17:11:59.065 I/RecDeviceTest( 4678): writing RecSpec(format=FLAC, rate=44100, channels=1, quality=high)
12-05 17:11:59.233 I/RecDeviceTest( 4678): wrote RecSpec(format=FLAC, rate=44100, channels=1, quality=high): 98293 bytes
12-05 17:11:59.233 I/RecDeviceTest( 4678): cutting FLAC
12-05 17:11:59.405 I/RecDeviceTest( 4678): decoding cut.flac
12-05 17:11:59.561 I/RecDeviceTest( 4678): decoding trim.flac
12-05 17:11:59.586 I/RecDeviceTest( 4678): writing RecSpec(format=MP3, rate=44100, channels=1, quality=high)
12-05 17:11:59.630 I/RecDeviceTest( 4678): wrote RecSpec(format=MP3, rate=44100, channels=1, quality=high): 96548 bytes
12-05 17:11:59.630 I/RecDeviceTest( 4678): cutting MP3
12-05 17:11:59.767 I/RecDeviceTest( 4678): decoding cut.mp3
12-05 17:11:59.981 I/RecDeviceTest( 4678): decoding trim.mp3
12-05 17:12:00.104 I/RecDeviceTest( 4678): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-05 17:12:00.317 I/RecDeviceTest( 4678): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 21532 bytes
12-05 17:12:00.317 I/RecDeviceTest( 4678): cutting THREE_GP
12-05 17:12:05.637 I/RecDeviceTest( 4678): decoding cut.3gp
12-05 17:12:11.005 I/RecDeviceTest( 4678): decoding trim.3gp
12-05 17:12:11.039 I/TestRunner( 4678): finished: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-05 17:12:11.042 I/TestRunner( 4678): started: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-05 17:12:11.045 I/TestRunner( 4678): finished: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-05 17:12:11.046 I/TestRunner( 4678): run finished: 5 tests, 0 failed, 0 ignored
```
