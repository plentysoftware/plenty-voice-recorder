# screens-sideways-p2-recorder: failure

- commit: ac25ab2464717141cb6d1e0e04dc2390de59e6ee
- ref: p2-recorder
- run: https://github.com/plentysoftware/plenty-voice-recorder/actions/runs/47598441421
- time: 2026-12-06T02:32:12Z

## Errors
```
e: file:///home/runner/work/plenty-voice-recorder/plenty-voice-recorder/app/build.gradle.kts:121:37: Expecting '(' to open a loop range
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1796524320945.json

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/plenty-voice-recorder/plenty-voice-recorder/app/build.gradle.kts' line: 121

* What went wrong:
Script compilation error:

  Line 121:     testImplementation(libs.json.for.tests)
                                                ^ Expecting '(' to open a loop range

```
## End of the log
```
To honour the JVM settings for this build a single-use Daemon process will be forked. For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/gradle_daemon.html#sec:disabling_the_daemon in the Gradle documentation.
Daemon will be stopped at the end of the build 
Type-safe project accessors is an incubating feature.

> Configure project :app
WARNING: The option setting 'android.enableJetifier=true' is deprecated.
The current default is 'false'.
It will be removed in version 10.0 of the Android Gradle plugin.
Add android.sync.suppressAgpWarnings=UNSUPPORTED_PROJECT_OPTION_USE to the gradle.properties file to suppress this warning.
e: file:///home/runner/work/plenty-voice-recorder/plenty-voice-recorder/app/build.gradle.kts:121:37: Expecting '(' to open a loop range
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__run-1796524320945.json

FAILURE: Build failed with an exception.

* Where:
Build file '/home/runner/work/plenty-voice-recorder/plenty-voice-recorder/app/build.gradle.kts' line: 121

* What went wrong:
Script compilation error:

  Line 121:     testImplementation(libs.json.for.tests)
                                                ^ Expecting '(' to open a loop range

1 error

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

BUILD FAILED in 11s
```
