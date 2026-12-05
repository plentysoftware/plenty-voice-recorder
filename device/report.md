# Device checks

<testsuite name="org.plentysoftware.recorder.DeviceTest" tests="5" failures="1" errors="0" skipped="0" time="58.808" timestamp="2026-12-05T16:47:27" hostname="localhost">
- <testcase name="waveformFromAFile" classname="org.plentysoftware.recorder.DeviceTest" time="6.456" />
- <testcase name="transcriptionFromStartToFinish" classname="org.plentysoftware.recorder.DeviceTest" time="1.540">
- <testcase name="everyFormatIsWrittenAndReadBack" classname="org.plentysoftware.recorder.DeviceTest" time="22.968" />
- <testcase name="trimAndCut" classname="org.plentysoftware.recorder.DeviceTest" time="27.839" />
- <testcase name="nativeCodeLoadsAndRefusesANonModel" classname="org.plentysoftware.recorder.DeviceTest" time="0.005" />
      <failure>java.lang.UnsatisfiedLinkError: No implementation found for long org.plentysoftware.recorder.Native.whisperLoad(java.lang.String) (tried Java_org_plentysoftware_recorder_Native_whisperLoad and Java_org_plentysoftware_recorder_Native_whisperLoad__Ljava_lang_String_2) - is the library loaded, e.g. System.loadLibrary?
	at org.plentysoftware.recorder.Native.whisperLoad(Native Method)
	at org.plentysoftware.recorder.DeviceTest.transcriptionFromStartToFinish(DeviceTest.kt:130)
</failure>

## What the emulator said
```
--------- beginning of main
12-05 16:46:28.708 I/TestRunner( 4805): run started: 5 tests
12-05 16:46:28.709 I/TestRunner( 4805): started: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:28.718 I/RecDeviceTest( 4805): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 16:46:34.992 I/RecDeviceTest( 4805): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 51157 bytes
12-05 16:46:35.180 I/TestRunner( 4805): finished: waveformFromAFile(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:35.182 I/TestRunner( 4805): started: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:36.721 I/RecDeviceTest( 4805): loading the model
12-05 16:46:36.722 E/TestRunner( 4805): failed: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:36.724 E/TestRunner( 4805): ----- begin exception -----
12-05 16:46:36.724 E/TestRunner( 4805): java.lang.UnsatisfiedLinkError: No implementation found for long org.plentysoftware.recorder.Native.whisperLoad(java.lang.String) (tried Java_org_plentysoftware_recorder_Native_whisperLoad and Java_org_plentysoftware_recorder_Native_whisperLoad__Ljava_lang_String_2) - is the library loaded, e.g. System.loadLibrary?
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.plentysoftware.recorder.Native.whisperLoad(Native Method)
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.plentysoftware.recorder.DeviceTest.transcriptionFromStartToFinish(DeviceTest.kt:130)
12-05 16:46:36.724 E/TestRunner( 4805): 	at java.lang.reflect.Method.invoke(Native Method)
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.junit.runners.model.FrameworkMethod$1.runReflectiveCall(FrameworkMethod.java:59)
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.junit.internal.runners.model.ReflectiveCallable.run(ReflectiveCallable.java:12)
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.junit.runners.model.FrameworkMethod.invokeExplosively(FrameworkMethod.java:56)
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.junit.internal.runners.statements.InvokeMethod.evaluate(InvokeMethod.java:17)
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.junit.internal.runners.statements.FailOnTimeout$CallableStatement.call(FailOnTimeout.java:299)
12-05 16:46:36.724 E/TestRunner( 4805): 	at org.junit.internal.runners.statements.FailOnTimeout$CallableStatement.call(FailOnTimeout.java:293)
12-05 16:46:36.724 E/TestRunner( 4805): 	at java.util.concurrent.FutureTask.run(FutureTask.java:264)
12-05 16:46:36.724 E/TestRunner( 4805): 	at java.lang.Thread.run(Thread.java:1012)
12-05 16:46:36.724 E/TestRunner( 4805): ----- end exception -----
12-05 16:46:36.725 I/TestRunner( 4805): finished: transcriptionFromStartToFinish(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:36.726 I/TestRunner( 4805): started: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:36.735 I/RecDeviceTest( 4805): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 16:46:42.565 I/RecDeviceTest( 4805): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 67133 bytes
12-05 16:46:42.614 I/RecDeviceTest( 4805): decoding device-m4a-44100-1.m4a
12-05 16:46:43.434 I/RecDeviceTest( 4805): writing RecSpec(format=M4A, rate=48000, channels=2, quality=high)
12-05 16:46:49.994 I/RecDeviceTest( 4805): wrote RecSpec(format=M4A, rate=48000, channels=2, quality=high): 98976 bytes
12-05 16:46:50.010 I/RecDeviceTest( 4805): decoding device-m4a-48000-2.m4a
12-05 16:46:50.728 I/RecDeviceTest( 4805): writing RecSpec(format=M4A, rate=8000, channels=1, quality=standard)
12-05 16:46:56.198 I/RecDeviceTest( 4805): wrote RecSpec(format=M4A, rate=8000, channels=1, quality=standard): 27040 bytes
12-05 16:46:56.210 I/RecDeviceTest( 4805): decoding device-m4a-8000-1.m4a
12-05 16:46:56.404 I/RecDeviceTest( 4805): writing RecSpec(format=WAV, rate=48000, channels=2, quality=high)
12-05 16:46:56.506 I/RecDeviceTest( 4805): wrote RecSpec(format=WAV, rate=48000, channels=2, quality=high): 768044 bytes
12-05 16:46:56.530 I/RecDeviceTest( 4805): decoding device-wav-48000-2.wav
12-05 16:46:56.564 I/RecDeviceTest( 4805): writing RecSpec(format=WAV, rate=16000, channels=1, quality=high)
12-05 16:46:56.576 I/RecDeviceTest( 4805): wrote RecSpec(format=WAV, rate=16000, channels=1, quality=high): 128044 bytes
12-05 16:46:56.593 I/RecDeviceTest( 4805): decoding device-wav-16000-1.wav
12-05 16:46:56.640 I/RecDeviceTest( 4805): writing RecSpec(format=FLAC, rate=44100, channels=2, quality=high)
12-05 16:46:57.816 I/RecDeviceTest( 4805): wrote RecSpec(format=FLAC, rate=44100, channels=2, quality=high): 65692 bytes
12-05 16:46:57.842 I/RecDeviceTest( 4805): decoding device-flac-44100-2.flac
12-05 16:46:57.909 I/RecDeviceTest( 4805): writing RecSpec(format=FLAC, rate=22050, channels=1, quality=high)
12-05 16:46:58.338 I/RecDeviceTest( 4805): wrote RecSpec(format=FLAC, rate=22050, channels=1, quality=high): 40995 bytes
12-05 16:46:58.403 I/RecDeviceTest( 4805): decoding device-flac-22050-1.flac
12-05 16:46:58.490 I/RecDeviceTest( 4805): writing RecSpec(format=MP3, rate=44100, channels=2, quality=high)
12-05 16:46:58.633 I/RecDeviceTest( 4805): wrote RecSpec(format=MP3, rate=44100, channels=2, quality=high): 97175 bytes
12-05 16:46:58.640 I/RecDeviceTest( 4805): decoding device-mp3-44100-2.mp3
12-05 16:46:58.769 I/RecDeviceTest( 4805): writing RecSpec(format=MP3, rate=8000, channels=1, quality=standard)
12-05 16:46:58.784 I/RecDeviceTest( 4805): wrote RecSpec(format=MP3, rate=8000, channels=1, quality=standard): 33408 bytes
12-05 16:46:58.790 I/RecDeviceTest( 4805): decoding device-mp3-8000-1.mp3
12-05 16:46:58.840 I/RecDeviceTest( 4805): writing RecSpec(format=MP3, rate=32000, channels=1, quality=high)
12-05 16:46:58.872 I/RecDeviceTest( 4805): wrote RecSpec(format=MP3, rate=32000, channels=1, quality=high): 65088 bytes
12-05 16:46:58.877 I/RecDeviceTest( 4805): decoding device-mp3-32000-1.mp3
12-05 16:46:58.976 I/RecDeviceTest( 4805): writing RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high)
12-05 16:46:59.298 I/RecDeviceTest( 4805): wrote RecSpec(format=THREE_GP, rate=48000, channels=2, quality=high): 15432 bytes
12-05 16:46:59.304 I/RecDeviceTest( 4805): decoding device-3gp-48000-2.3gp
12-05 16:46:59.401 I/RecDeviceTest( 4805): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-05 16:46:59.602 I/RecDeviceTest( 4805): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 15432 bytes
12-05 16:46:59.610 I/RecDeviceTest( 4805): decoding device-3gp-44100-1.3gp
12-05 16:46:59.696 I/TestRunner( 4805): finished: everyFormatIsWrittenAndReadBack(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:59.698 I/TestRunner( 4805): started: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-05 16:46:59.704 I/RecDeviceTest( 4805): writing RecSpec(format=WAV, rate=44100, channels=1, quality=high)
12-05 16:46:59.734 I/RecDeviceTest( 4805): wrote RecSpec(format=WAV, rate=44100, channels=1, quality=high): 529244 bytes
12-05 16:46:59.735 I/RecDeviceTest( 4805): cutting WAV
12-05 16:46:59.800 I/RecDeviceTest( 4805): decoding cut.wav
12-05 16:46:59.900 I/RecDeviceTest( 4805): decoding trim.wav
12-05 16:46:59.943 I/RecDeviceTest( 4805): writing RecSpec(format=M4A, rate=44100, channels=1, quality=high)
12-05 16:47:05.539 I/RecDeviceTest( 4805): wrote RecSpec(format=M4A, rate=44100, channels=1, quality=high): 99083 bytes
12-05 16:47:05.540 I/RecDeviceTest( 4805): cutting M4A
12-05 16:47:12.186 I/RecDeviceTest( 4805): decoding cut.m4a
12-05 16:47:18.395 I/RecDeviceTest( 4805): decoding trim.m4a
12-05 16:47:18.500 I/RecDeviceTest( 4805): writing RecSpec(format=FLAC, rate=44100, channels=1, quality=high)
12-05 16:47:18.777 I/RecDeviceTest( 4805): wrote RecSpec(format=FLAC, rate=44100, channels=1, quality=high): 98293 bytes
12-05 16:47:18.777 I/RecDeviceTest( 4805): cutting FLAC
12-05 16:47:19.652 I/RecDeviceTest( 4805): decoding cut.flac
12-05 16:47:20.561 I/RecDeviceTest( 4805): decoding trim.flac
12-05 16:47:20.619 I/RecDeviceTest( 4805): writing RecSpec(format=MP3, rate=44100, channels=1, quality=high)
12-05 16:47:20.689 I/RecDeviceTest( 4805): wrote RecSpec(format=MP3, rate=44100, channels=1, quality=high): 96548 bytes
12-05 16:47:20.689 I/RecDeviceTest( 4805): cutting MP3
12-05 16:47:21.203 I/RecDeviceTest( 4805): decoding cut.mp3
12-05 16:47:21.556 I/RecDeviceTest( 4805): decoding trim.mp3
12-05 16:47:21.623 I/RecDeviceTest( 4805): writing RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high)
12-05 16:47:21.895 I/RecDeviceTest( 4805): wrote RecSpec(format=THREE_GP, rate=44100, channels=1, quality=high): 21532 bytes
12-05 16:47:21.895 I/RecDeviceTest( 4805): cutting THREE_GP
12-05 16:47:27.284 I/RecDeviceTest( 4805): decoding cut.3gp
12-05 16:47:27.497 I/RecDeviceTest( 4805): decoding trim.3gp
12-05 16:47:27.537 I/TestRunner( 4805): finished: trimAndCut(org.plentysoftware.recorder.DeviceTest)
12-05 16:47:27.541 I/TestRunner( 4805): started: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-05 16:47:27.548 I/TestRunner( 4805): finished: nativeCodeLoadsAndRefusesANonModel(org.plentysoftware.recorder.DeviceTest)
12-05 16:47:27.549 I/TestRunner( 4805): run finished: 5 tests, 1 failed, 0 ignored
```
