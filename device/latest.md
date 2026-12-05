# device: failure

- commit: 2192060c8f901577502da541ffd2ce24f3555119
- ref: v0.5
- run: https://github.com/plentysoftware/plenty-voice-recorder/actions/runs/47541737026
- time: 2026-12-05T16:47:52Z

## Errors
```
FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:connectedFossDebugAndroidTest'.
> There were failing tests. See the report at: file:///home/runner/work/plenty-voice-recorder/plenty-voice-recorder/app/build/reports/androidTests/connected/debug/flavors/foss/index.html

* Try:
> Run with --stacktrace option to get the stack trace.
```
## End of the log
```
> Task :app:generateFossDebugAndroidTestRFile UP-TO-DATE
> Task :app:javaPreCompileFossDebugAndroidTest UP-TO-DATE
> Task :app:generateFossDebugAssets UP-TO-DATE
> Task :app:generateFossDebugGlobalSynthetics UP-TO-DATE
> Task :plenty-apps:commons:dataBindingGenBaseClassesDebug UP-TO-DATE
> Task :plenty-apps:commons:generateDebugRFile UP-TO-DATE
> Task :app:checkFossDebugDuplicateClasses UP-TO-DATE
> Task :app:desugarFossDebugFileDependencies UP-TO-DATE
> Task :app:mergeExtDexFossDebug UP-TO-DATE
> Task :app:preFossReleaseBuild UP-TO-DATE
> Task :plenty-apps:commons:kspDebugKotlin UP-TO-DATE
> Task :plenty-apps:commons:compileDebugKotlin UP-TO-DATE
> Task :plenty-apps:commons:javaPreCompileDebug UP-TO-DATE
> Task :plenty-apps:commons:compileDebugJavaWithJavac UP-TO-DATE
> Task :plenty-apps:commons:bundleLibCompileToJarDebug UP-TO-DATE
> Task :plenty-apps:commons:writeDebugAarMetadata UP-TO-DATE
> Task :plenty-apps:commons:extractDeepLinksDebug UP-TO-DATE
> Task :plenty-apps:commons:processDebugManifest UP-TO-DATE
> Task :plenty-apps:commons:mapDebugSourceSetPaths UP-TO-DATE
> Task :plenty-apps:commons:compileDebugLibraryResources UP-TO-DATE
> Task :plenty-apps:commons:generateDebugAssets UP-TO-DATE
> Task :plenty-apps:commons:mergeDebugAssets UP-TO-DATE
> Task :plenty-apps:commons:compressDebugJavaRes UP-TO-DATE
> Task :plenty-apps:commons:bundleLibRuntimeToDirDebug UP-TO-DATE
> Task :plenty-apps:commons:mergeDebugJniLibFolders UP-TO-DATE
> Task :plenty-apps:commons:mergeDebugNativeLibs NO-SOURCE
> Task :plenty-apps:commons:copyDebugJniLibsProjectOnly UP-TO-DATE
> Task :app:configureCMakeRelease[arm64-v8a]
> Task :app:mergeFossDebugResources UP-TO-DATE
> Task :app:processFossDebugNavigationResources UP-TO-DATE
> Task :app:parseFossDebugLocalResources UP-TO-DATE
> Task :app:dataBindingGenBaseClassesFossDebug UP-TO-DATE
> Task :app:generateFossDebugRFile UP-TO-DATE
> Task :app:compileFossDebugKotlin UP-TO-DATE
> Task :app:compileFossDebugJavaWithJavac UP-TO-DATE
> Task :app:checkFossDebugAarMetadata UP-TO-DATE
> Task :app:compileFossDebugNavigationResources UP-TO-DATE
> Task :app:processFossDebugMainManifest UP-TO-DATE
> Task :app:processFossDebugManifest UP-TO-DATE
> Task :app:processFossDebugManifestForPackage UP-TO-DATE
> Task :app:processFossDebugResources UP-TO-DATE
> Task :app:bundleFossDebugClassesToCompileJar UP-TO-DATE
> Task :app:dataBindingGenBaseClassesFossDebugAndroidTest UP-TO-DATE
> Task :app:mergeFossDebugAndroidTestManifest UP-TO-DATE
> Task :app:processFossDebugAndroidTestManifest UP-TO-DATE
> Task :app:generateFossDebugAndroidTestBuildConfig UP-TO-DATE
> Task :app:compileFossDebugAndroidTestKotlin UP-TO-DATE
> Task :app:compileFossDebugAndroidTestJavaWithJavac UP-TO-DATE
> Task :app:mergeFossDebugAssets UP-TO-DATE
> Task :app:compressFossDebugAssets UP-TO-DATE
> Task :app:compressFossDebugJavaRes UP-TO-DATE
> Task :app:mergeFossDebugJavaResource UP-TO-DATE
> Task :app:mergeLibDexFossDebug UP-TO-DATE
> Task :app:dexBuilderFossDebug UP-TO-DATE
> Task :app:mergeProjectDexFossDebug UP-TO-DATE
> Task :app:buildCMakeRelease[arm64-v8a]
> Task :app:configureCMakeRelease[armeabi-v7a]
> Task :app:buildCMakeRelease[armeabi-v7a]
> Task :app:configureCMakeRelease[x86_64]
> Task :app:buildCMakeRelease[x86_64]
> Task :app:mergeFossDebugJniLibFolders UP-TO-DATE
> Task :app:mergeFossDebugNativeLibs UP-TO-DATE
> Task :app:stripFossDebugDebugSymbols UP-TO-DATE
> Task :app:validateSigningFossDebug
> Task :app:writeFossDebugAppMetadata UP-TO-DATE
> Task :app:writeFossDebugSigningConfigVersions UP-TO-DATE
> Task :app:generateFossDebugAndroidTestAssets UP-TO-DATE
> Task :app:mergeFossDebugAndroidTestAssets UP-TO-DATE
> Task :app:compressFossDebugAndroidTestAssets UP-TO-DATE
> Task :app:generateFossDebugAndroidTestGlobalSynthetics UP-TO-DATE
> Task :app:checkFossDebugAndroidTestDuplicateClasses UP-TO-DATE
> Task :app:desugarFossDebugAndroidTestFileDependencies UP-TO-DATE
> Task :app:mergeExtDexFossDebugAndroidTest UP-TO-DATE
> Task :app:compressFossDebugAndroidTestJavaRes UP-TO-DATE
> Task :app:mergeFossDebugAndroidTestJavaResource UP-TO-DATE
> Task :app:mergeLibDexFossDebugAndroidTest UP-TO-DATE
> Task :app:checkFossDebugAndroidTestAarMetadata UP-TO-DATE
> Task :app:mapFossDebugAndroidTestSourceSetPaths UP-TO-DATE
> Task :app:compileFossDebugAndroidTestNavigationResources UP-TO-DATE
> Task :app:processFossDebugAndroidTestResources UP-TO-DATE
> Task :app:dexBuilderFossDebugAndroidTest UP-TO-DATE
> Task :app:mergeProjectDexFossDebugAndroidTest UP-TO-DATE
> Task :app:mergeFossDebugAndroidTestJniLibFolders UP-TO-DATE
> Task :app:mergeFossDebugAndroidTestNativeLibs NO-SOURCE
> Task :app:stripFossDebugAndroidTestDebugSymbols NO-SOURCE
> Task :app:validateSigningFossDebugAndroidTest UP-TO-DATE
> Task :app:writeFossDebugAndroidTestSigningConfigVersions UP-TO-DATE
> Task :app:packageFossDebugAndroidTest
> Task :app:createFossDebugAndroidTestApkListingFileRedirect UP-TO-DATE
> Task :app:packageFossDebug
> Task :app:createFossDebugApkListingFileRedirect UP-TO-DATE

> Task :app:connectedFossDebugAndroidTest
Running tests on devices: test(AVD) - 14

> Task :app:connectedFossDebugAndroidTest FAILED
gradle/actions: Writing build results to /home/runner/work/_temp/.gradle-actions/build-results/__reactivecircus_android-emulator-runner-1796489144819.json

[Incubating] Problems report is available at: file:///home/runner/work/plenty-voice-recorder/plenty-voice-recorder/build/reports/problems/problems-report.html

FAILURE: Build failed with an exception.

* What went wrong:
Execution failed for task ':app:connectedFossDebugAndroidTest'.
> There were failing tests. See the report at: file:///home/runner/work/plenty-voice-recorder/plenty-voice-recorder/app/build/reports/androidTests/connected/debug/flavors/foss/index.html

* Try:
> Run with --stacktrace option to get the stack trace.
> Run with --info or --debug option to get more log output.
> Run with --scan to get full insights from a Build Scan (powered by Develocity).
> Get more help at https://help.gradle.org.

Deprecated Gradle features were used in this build, making it incompatible with Gradle 10.

You can use '--warning-mode all' to show the individual deprecation warnings and determine if they come from your own scripts or plugins.

For more on this, please refer to https://docs.gradle.org/9.8.2/userguide/command_line_interface.html#sec:command_line_warnings in the Gradle documentation.

BUILD FAILED in 1m 51s
106 actionable tasks: 10 executed, 96 up-to-date
```
