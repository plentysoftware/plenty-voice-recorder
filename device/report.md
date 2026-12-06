# Device checks

<testsuite name="org.plentysoftware.recorder.DeviceTest" tests="5" failures="0" errors="0" skipped="0" time="76.521" timestamp="2026-12-06T21:28:34" hostname="localhost">
- <testcase name="waveformFromAFile" classname="org.plentysoftware.recorder.DeviceTest" time="7.008" />
- <testcase name="transcriptionFromStartToFinish" classname="org.plentysoftware.recorder.DeviceTest" time="7.999" />
- <testcase name="everyFormatIsWrittenAndReadBack" classname="org.plentysoftware.recorder.DeviceTest" time="34.528" />
- <testcase name="trimAndCut" classname="org.plentysoftware.recorder.DeviceTest" time="26.984" />
- <testcase name="nativeCodeLoadsAndRefusesANonModel" classname="org.plentysoftware.recorder.DeviceTest" time="0.002" />

## What the emulator said
```
--------- beginning of main
12-06 21:27:17.966 I/TestRunner( 4616): run started: 5 tests
12-06 21:27:17.970 I/TestRunner( 4616): started: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-06 21:27:17.992 I/RecDeviceTest( 4616): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-06 21:27:24.703 I/RecDeviceTest( 4616): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 51157 bytes
12-06 21:27:24.989 I/TestRunner( 4616): finished: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-06 21:27:24.992 I/TestRunner( 4616): started: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-06 21:27:25.971 I/RecDeviceTest( 4616): loading the model
12-06 21:27:26.079 I/RecDeviceTest( 4616): transcribing with the native code
12-06 21:27:28.459 I/RecDeviceTest( 4616): transcribing through the app
12-06 21:27:32.995 I/TestRunner( 4616): finished: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-06 21:27:32.998 I/TestRunner( 4616): started: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-06 21:27:33.003 I/RecDeviceTest( 4616): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-06 21:27:39.355 I/RecDeviceTest( 4616): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 67133 bytes
12-06 21:27:39.366 I/RecDeviceTest( 4616): decoding device-m4a-44100-1.m4a
12-06 21:27:39.525 I/RecDeviceTest( 4616): writing RecSpec(format=M4A, rate=48000, channels=2, quality=high)
12-06 21:27:45.099 I/RecDeviceTest( 4616): wrote RecSpec(format=M4A, rate=48000, channels=2, quality=high): 98976 bytes
12-06 21:27:45.125 I/RecDeviceTest( 4616): decoding device-m4a-48000-2.m4a
12-06 21:27:45.633 I/RecDeviceTest( 4616): writing RecSpec(format=M4A, rate=8000, channels=1, quality=standard)
12-06 21:27:53.212 I/RecDeviceTest( 4616): wrote RecSpec(format=M4A, rate=8000, channels=1, quality=standard): 27040 bytes
12-06 21:27:53.264 I/RecDeviceTest( 4616): decoding device-m4a-8000-1.m4a
12-06 21:27:54.203 I/RecDeviceTest( 4616): writing RecSpec(format=WAV, rate=48000, channels=2, quality=high)
12-06 21:27:55.112 I/RecDeviceTest( 4616): wrote RecSpec(format=WAV, rate=48000, channels=2, quality=high): 768044 bytes
12-06 21:27:55.190 I/RecDeviceTest( 4616): decoding device-wav-48000-2.wav
12-06 21:27:55.779 I/RecDeviceTest( 4616): writing RecSpec(format=WAV, rate=16000, channels=1, quality=high)
12-06 21:27:56.048 I/RecDeviceTest( 4616): wrote RecSpec(format=WAV, rate=16000, channels=1, quality=high): 128044 bytes
12-06 21:27:56.090 I/RecDeviceTest( 4616): decoding device-wav-16000-1.wav
12-06 21:27:56.504 I/RecDeviceTest( 4616): writing RecSpec(format=FLAC, rate=44100, channels=2, quality=high)
12-06 21:27:58.807 I/RecDeviceTest( 4616): wrote RecSpec(format=FLAC, rate=44100, channels=2, quality=high): 65692 bytes
12-06 21:27:58.821 I/RecDeviceTest( 4616): decoding device-flac-44100-2.flac
12-06 21:27:58.891 I/RecDeviceTest( 4616): writing RecSpec(format=FLAC, rate=22050, channels=1, quality=high)
12-06 21:27:59.093 I/RecDeviceTest( 4616): wrote RecSpec(format=FLAC, rate=22050, channels=1, quality=high): 40995 bytes
12-06 21:27:59.101 I/RecDeviceTest( 4616): decoding device-flac-22050-1.flac
12-06 21:27:59.254 I/RecDeviceTest( 4616): writing RecSpec(format=MP3, rate=44100, channels=2, quality=high)
12-06 21:27:59.615 I/RecDeviceTest( 4616): wrote RecSpec(format=MP3, rate=44100, channels=2, quality=high): 97175 bytes
12-06 21:27:59.624 I/RecDeviceTest( 4616): decoding device-mp3-44100-2.mp3
12-06 21:27:59.799 I/RecDeviceTest( 4616): writing RecSpec(format=MP3, rate=8000, channels=1, quality=standard)
12-06 21:27:59.814 I/RecDeviceTest( 4616): wrote RecSpec(format=MP3, rate=8000, channels=1, quality=standard): 33408 bytes
12-06 21:27:59.837 I/RecDeviceTest( 4616): decoding device-mp3-8000-1.mp3
12-06 21:27:59.946 I/RecDeviceTest( 4616): writing RecSpec(format=MP3, rate=32000, channels=1, quality=high)
12-06 21:28:00.025 I/RecDeviceTest( 4616): wrote RecSpec(format=MP3, rate=32000, channels=1, quality=high): 65088 bytes
12-06 21:28:00.033 I/RecDeviceTest( 4616): decoding device-mp3-32000-1.mp3
12-06 21:28:00.183 I/RecDeviceTest( 4616): writing RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high)
12-06 21:28:07.118 I/RecDeviceTest( 4616): wrote RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high): 15432 bytes
12-06 21:28:07.125 I/RecDeviceTest( 4616): decoding device-3gp-48000-2.3gp
12-06 21:28:07.197 I/RecDeviceTest( 4616): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-06 21:28:07.429 I/RecDeviceTest( 4616): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 15432 bytes
12-06 21:28:07.436 I/RecDeviceTest( 4616): decoding device-3gp-44100-1.3gp
12-06 21:28:07.527 I/TestRunner( 4616): finished: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-06 21:28:07.531 I/TestRunner( 4616): started: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-06 21:28:07.535 I/RecDeviceTest( 4616): writing RecSpec(format=WAV, rate=44100, channels=1, quality=high)
12-06 21:28:07.582 I/RecDeviceTest( 4616): wrote RecSpec(format=WAV, rate=44100, channels=1, quality=high): 529244 bytes
12-06 21:28:07.582 I/RecDeviceTest( 4616): cutting WAV
12-06 21:28:07.647 I/RecDeviceTest( 4616): decoding cut.wav
12-06 21:28:07.715 I/RecDeviceTest( 4616): decoding trim.wav
12-06 21:28:07.744 I/RecDeviceTest( 4616): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-06 21:28:13.257 I/RecDeviceTest( 4616): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 99083 bytes
12-06 21:28:13.257 I/RecDeviceTest( 4616): cutting M4A
12-06 21:28:18.843 I/RecDeviceTest( 4616): decoding cut.m4a
12-06 21:28:24.576 I/RecDeviceTest( 4616): decoding trim.m4a
12-06 21:28:24.746 I/RecDeviceTest( 4616): writing RecSpec(format=FLAC, rate=44100, channels=1, quality=high)
12-06 21:28:25.189 I/RecDeviceTest( 4616): wrote RecSpec(format=FLAC, rate=44100, channels=1, quality=high): 98293 bytes
12-06 21:28:25.189 I/RecDeviceTest( 4616): cutting FLAC
12-06 21:28:26.017 I/RecDeviceTest( 4616): decoding cut.flac
12-06 21:28:26.635 I/RecDeviceTest( 4616): decoding trim.flac
12-06 21:28:26.697 I/RecDeviceTest( 4616): writing RecSpec(format=MP3, rate=44100, channels=1, quality=high)
12-06 21:28:26.831 I/RecDeviceTest( 4616): wrote RecSpec(format=MP3, rate=44100, channels=1, quality=high): 96548 bytes
12-06 21:28:26.831 I/RecDeviceTest( 4616): cutting MP3
12-06 21:28:27.245 I/RecDeviceTest( 4616): decoding cut.mp3
12-06 21:28:27.967 I/RecDeviceTest( 4616): decoding trim.mp3
12-06 21:28:28.231 I/RecDeviceTest( 4616): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-06 21:28:28.537 I/RecDeviceTest( 4616): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 21532 bytes
12-06 21:28:28.537 I/RecDeviceTest( 4616): cutting THREE_GP
12-06 21:28:33.885 I/RecDeviceTest( 4616): decoding cut.3gp
12-06 21:28:34.469 I/RecDeviceTest( 4616): decoding trim.3gp
12-06 21:28:34.516 I/TestRunner( 4616): finished: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-06 21:28:34.518 I/TestRunner( 4616): started: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-06 21:28:34.522 I/TestRunner( 4616): finished: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-06 21:28:34.524 I/TestRunner( 4616): run finished: 5 tests, 0 failed, 0 ignored
```
