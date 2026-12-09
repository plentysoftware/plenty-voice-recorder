# Device checks

<testsuite name="org.plentysoftware.recorder.DeviceTest" tests="5" failures="0" errors="0" skipped="0" time="65.218" timestamp="2026-12-09T15:21:17" hostname="localhost">
- <testcase name="waveformFromAFile" classname="org.plentysoftware.recorder.DeviceTest" time="7.051" />
- <testcase name="transcriptionFromStartToFinish" classname="org.plentysoftware.recorder.DeviceTest" time="11.059" />
- <testcase name="everyFormatIsWrittenAndReadBack" classname="org.plentysoftware.recorder.DeviceTest" time="21.511" />
- <testcase name="trimAndCut" classname="org.plentysoftware.recorder.DeviceTest" time="25.579" />
- <testcase name="nativeCodeLoadsAndRefusesANonModel" classname="org.plentysoftware.recorder.DeviceTest" time="0.018" />

## What the emulator said
```
--------- beginning of main
12-09 15:20:12.201 I/TestRunner( 5074): run started: 5 tests
12-09 15:20:12.205 I/TestRunner( 5074): started: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-09 15:20:12.227 I/RecDeviceTest( 5074): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-09 15:20:18.500 I/RecDeviceTest( 5074): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 51157 bytes
12-09 15:20:19.267 I/TestRunner( 5074): finished: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-09 15:20:19.273 I/TestRunner( 5074): started: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-09 15:20:20.731 I/RecDeviceTest( 5074): loading the model
12-09 15:20:20.993 I/RecDeviceTest( 5074): transcribing with the native code
12-09 15:20:23.797 I/RecDeviceTest( 5074): transcribing through the app
12-09 15:20:30.334 I/TestRunner( 5074): finished: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-09 15:20:30.335 I/TestRunner( 5074): started: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-09 15:20:30.338 I/RecDeviceTest( 5074): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-09 15:20:30.440 I/RecDeviceTest( 5074): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 67133 bytes
12-09 15:20:30.459 I/RecDeviceTest( 5074): decoding device-m4a-44100-1.m4a
12-09 15:20:30.602 I/RecDeviceTest( 5074): writing RecSpec(format=M4A, rate=48000, channels=2, quality=high)
12-09 15:20:36.042 I/RecDeviceTest( 5074): wrote RecSpec(format=M4A, rate=48000, channels=2, quality=high): 98976 bytes
12-09 15:20:36.074 I/RecDeviceTest( 5074): decoding device-m4a-48000-2.m4a
12-09 15:20:36.674 I/RecDeviceTest( 5074): writing RecSpec(format=M4A, rate=8000, channels=1, quality=standard)
12-09 15:20:41.990 I/RecDeviceTest( 5074): wrote RecSpec(format=M4A, rate=8000, channels=1, quality=standard): 27040 bytes
12-09 15:20:41.996 I/RecDeviceTest( 5074): decoding device-m4a-8000-1.m4a
12-09 15:20:42.074 I/RecDeviceTest( 5074): writing RecSpec(format=WAV, rate=48000, channels=2, quality=high)
12-09 15:20:42.129 I/RecDeviceTest( 5074): wrote RecSpec(format=WAV, rate=48000, channels=2, quality=high): 768044 bytes
12-09 15:20:42.139 I/RecDeviceTest( 5074): decoding device-wav-48000-2.wav
12-09 15:20:42.174 I/RecDeviceTest( 5074): writing RecSpec(format=WAV, rate=16000, channels=1, quality=high)
12-09 15:20:42.185 I/RecDeviceTest( 5074): wrote RecSpec(format=WAV, rate=16000, channels=1, quality=high): 128044 bytes
12-09 15:20:42.192 I/RecDeviceTest( 5074): decoding device-wav-16000-1.wav
12-09 15:20:42.212 I/RecDeviceTest( 5074): writing RecSpec(format=FLAC, rate=44100, channels=2, quality=high)
12-09 15:20:43.418 I/RecDeviceTest( 5074): wrote RecSpec(format=FLAC, rate=44100, channels=2, quality=high): 65692 bytes
12-09 15:20:43.435 I/RecDeviceTest( 5074): decoding device-flac-44100-2.flac
12-09 15:20:43.500 I/RecDeviceTest( 5074): writing RecSpec(format=FLAC, rate=22050, channels=1, quality=high)
12-09 15:20:43.644 I/RecDeviceTest( 5074): wrote RecSpec(format=FLAC, rate=22050, channels=1, quality=high): 40995 bytes
12-09 15:20:43.652 I/RecDeviceTest( 5074): decoding device-flac-22050-1.flac
12-09 15:20:43.697 I/RecDeviceTest( 5074): writing RecSpec(format=MP3, rate=44100, channels=2, quality=high)
12-09 15:20:43.787 I/RecDeviceTest( 5074): wrote RecSpec(format=MP3, rate=44100, channels=2, quality=high): 97175 bytes
12-09 15:20:43.794 I/RecDeviceTest( 5074): decoding device-mp3-44100-2.mp3
12-09 15:20:43.954 I/RecDeviceTest( 5074): writing RecSpec(format=MP3, rate=8000, channels=1, quality=standard)
12-09 15:20:44.027 I/RecDeviceTest( 5074): wrote RecSpec(format=MP3, rate=8000, channels=1, quality=standard): 33408 bytes
12-09 15:20:44.034 I/RecDeviceTest( 5074): decoding device-mp3-8000-1.mp3
12-09 15:20:44.143 I/RecDeviceTest( 5074): writing RecSpec(format=MP3, rate=32000, channels=1, quality=high)
12-09 15:20:44.174 I/RecDeviceTest( 5074): wrote RecSpec(format=MP3, rate=32000, channels=1, quality=high): 65088 bytes
12-09 15:20:44.179 I/RecDeviceTest( 5074): decoding device-mp3-32000-1.mp3
12-09 15:20:44.343 I/RecDeviceTest( 5074): writing RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high)
12-09 15:20:51.246 I/RecDeviceTest( 5074): wrote RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high): 15432 bytes
12-09 15:20:51.273 I/RecDeviceTest( 5074): decoding device-3gp-48000-2.3gp
12-09 15:20:51.465 I/RecDeviceTest( 5074): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-09 15:20:51.758 I/RecDeviceTest( 5074): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 15432 bytes
12-09 15:20:51.768 I/RecDeviceTest( 5074): decoding device-3gp-44100-1.3gp
12-09 15:20:51.845 I/TestRunner( 5074): finished: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-09 15:20:51.847 I/TestRunner( 5074): started: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-09 15:20:51.852 I/RecDeviceTest( 5074): writing RecSpec(format=WAV, rate=44100, channels=1, quality=high)
12-09 15:20:51.908 I/RecDeviceTest( 5074): wrote RecSpec(format=WAV, rate=44100, channels=1, quality=high): 529244 bytes
12-09 15:20:51.908 I/RecDeviceTest( 5074): cutting WAV
12-09 15:20:51.974 I/RecDeviceTest( 5074): decoding cut.wav
12-09 15:20:52.071 I/RecDeviceTest( 5074): decoding trim.wav
12-09 15:20:52.101 I/RecDeviceTest( 5074): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-09 15:20:52.305 I/RecDeviceTest( 5074): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 99083 bytes
12-09 15:20:52.305 I/RecDeviceTest( 5074): cutting M4A
12-09 15:20:52.928 I/RecDeviceTest( 5074): decoding cut.m4a
12-09 15:20:58.722 I/RecDeviceTest( 5074): decoding trim.m4a
12-09 15:20:58.890 I/RecDeviceTest( 5074): writing RecSpec(format=FLAC, rate=44100, channels=1, quality=high)
12-09 15:20:59.404 I/RecDeviceTest( 5074): wrote RecSpec(format=FLAC, rate=44100, channels=1, quality=high): 98293 bytes
12-09 15:20:59.405 I/RecDeviceTest( 5074): cutting FLAC
12-09 15:20:59.804 I/RecDeviceTest( 5074): decoding cut.flac
12-09 15:21:00.123 I/RecDeviceTest( 5074): decoding trim.flac
12-09 15:21:00.167 I/RecDeviceTest( 5074): writing RecSpec(format=MP3, rate=44100, channels=1, quality=high)
12-09 15:21:00.280 I/RecDeviceTest( 5074): wrote RecSpec(format=MP3, rate=44100, channels=1, quality=high): 96548 bytes
12-09 15:21:00.281 I/RecDeviceTest( 5074): cutting MP3
12-09 15:21:00.540 I/RecDeviceTest( 5074): decoding cut.mp3
12-09 15:21:00.981 I/RecDeviceTest( 5074): decoding trim.mp3
12-09 15:21:01.038 I/RecDeviceTest( 5074): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-09 15:21:06.549 I/RecDeviceTest( 5074): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 21532 bytes
12-09 15:21:06.549 I/RecDeviceTest( 5074): cutting THREE_GP
12-09 15:21:11.885 I/RecDeviceTest( 5074): decoding cut.3gp
12-09 15:21:17.249 I/RecDeviceTest( 5074): decoding trim.3gp
12-09 15:21:17.426 I/TestRunner( 5074): finished: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-09 15:21:17.428 I/TestRunner( 5074): started: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-09 15:21:17.447 I/TestRunner( 5074): finished: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-09 15:21:17.449 I/TestRunner( 5074): run finished: 5 tests, 0 failed, 0 ignored
```
