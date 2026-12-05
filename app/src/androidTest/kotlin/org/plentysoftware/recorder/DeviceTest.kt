package org.plentysoftware.recorder

import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import java.io.File
import kotlin.math.PI
import kotlin.math.sin

/**
 * Checks on a real Android (the Device workflow's emulator): every format the app records is written with the app's
 * own writers and read back by Android; trimming and cutting; the native code; and, when the workflow has put FUTO's
 * English-39 model and a test recording in this test's assets, transcription from start to finish.
 */
@RunWith(AndroidJUnit4::class)
class DeviceTest {
    private val context = InstrumentationRegistry.getInstrumentation().targetContext
    private val testAssets = InstrumentationRegistry.getInstrumentation().context.assets

    private fun tone(seconds: Int, rate: Int, channels: Int): ShortArray = ShortArray(seconds * rate * channels) { i ->
        val t = (i / channels).toDouble() / rate
        (sin(2 * PI * 440 * t) * 9000 * (0.6 + 0.4 * sin(2 * PI * 0.5 * t))).toInt().toShort()
    }

    private fun log(m: String) = android.util.Log.i("RecDeviceTest", m)

    private fun write(spec: RecSpec, seconds: Int): File {
        log("writing $spec")
        val f = File(context.cacheDir, "device-${spec.format.id}-${spec.rate}-${spec.channels}.${spec.format.ext}")
        f.delete()
        val w = SoundWriters.open(context, f, spec)
        val pcm = tone(seconds, spec.rate, spec.channels)
        // in the same size pieces as recording (a twentieth of a second)
        val step = spec.rate / 20 * spec.channels
        var i = 0
        while (i < pcm.size) {
            val n = minOf(step, pcm.size - i)
            w.write(pcm.copyOfRange(i, i + n), n)
            i += n
        }
        w.finish()
        log("wrote $spec: ${f.length()} bytes")
        return f
    }

    private fun decodedMs(f: File): Long {
        log("decoding ${f.name}")
        var frames = 0L
        var rate = 0
        assertTrue("decodes ${f.name}", AudioFiles.decode(f) { _, count, r, ch -> frames += count / ch; rate = r; true })
        return frames * 1000 / maxOf(1, rate)
    }

    @Test(timeout = 240_000) fun everyFormatIsWrittenAndReadBack() {
        val specs = listOf(
            RecSpec(RecFormat.M4A, 44_100, 1), RecSpec(RecFormat.M4A, 48_000, 2), RecSpec(RecFormat.M4A, 8_000, 1, "standard"),
            RecSpec(RecFormat.WAV, 48_000, 2), RecSpec(RecFormat.WAV, 16_000, 1),
            RecSpec(RecFormat.FLAC, 44_100, 2), RecSpec(RecFormat.FLAC, 22_050, 1),
            RecSpec(RecFormat.MP3, 44_100, 2), RecSpec(RecFormat.MP3, 8_000, 1, "standard"), RecSpec(RecFormat.MP3, 32_000, 1),
            RecSpec(RecFormat.THREE_GP, 48_000, 2), RecSpec(RecFormat.THREE_GP, 44_100, 1),
        )
        for (s in specs) {
            val f = write(s, 4)
            val info = AudioFiles.info(f, s.format.ext)
            assertNotNull("info for $s", info)
            val want = s.effective()
            assertEquals("rate of $s", want.rate, info!!.rate)
            assertEquals("channels of $s", want.channels, info.channels)
            assertEquals("length of $s", 4000.0, RecStore.durationOf(f)!! * 1000.0, 1000.0)
            assertEquals("decoded length of $s", 4000.0, decodedMs(f).toDouble(), 250.0)
        }
    }

    @Test(timeout = 240_000) fun trimAndCut() {
        for (format in listOf(RecFormat.WAV, RecFormat.M4A, RecFormat.FLAC, RecFormat.MP3, RecFormat.THREE_GP)) {
            val src = write(RecSpec(format, 44_100, 1), 6)
            log("cutting $format")
            val cut = File(context.cacheDir, "cut.${format.ext}")
            assertTrue("cut $format", AudioFiles.edit(context, src, cut, RecSpec(format), 1000, 3000, keep = false) {})
            assertEquals("cut $format", 4000.0, decodedMs(cut).toDouble(), 300.0)
            val trim = File(context.cacheDir, "trim.${format.ext}")
            assertTrue("trim $format", AudioFiles.edit(context, src, trim, RecSpec(format), 1000, 3000, keep = true) {})
            assertEquals("trim $format", 2000.0, decodedMs(trim).toDouble(), 300.0)
        }
    }

    @Test(timeout = 240_000) fun waveformFromAFile() {
        val f = write(RecSpec(RecFormat.M4A, 44_100, 1), 3)
        val r = RecStore.Recording(id = "device-peaks", name = "x", file = f.name, seconds = 3, made = 0, size = f.length())
        AudioFiles.dropPeaks(context, r.id)
        val p = AudioFiles.peaks(context, r, f)
        assertNotNull(p)
        assertEquals(3.0 * AudioFiles.PEAKS_PER_SECOND, p!!.size.toDouble(), 4.0)
        assertTrue(p.maxOrNull()!! > 0.5f)
    }

    @Test(timeout = 240_000) fun nativeCodeLoadsAndRefusesANonModel() {
        assertTrue(Native.available(context))
        val junk = File(context.cacheDir, "junk.bin").apply { writeBytes(ByteArray(1000) { it.toByte() }) }
        assertEquals(0L, Native.whisperLoad(junk.absolutePath))
    }

    /** Only when the workflow has put the model and a recording in the test's assets. */
    private fun asset(name: String, to: File): Boolean = try {
        testAssets.open(name).use { input -> to.outputStream().use { input.copyTo(it) } }
        true
    } catch (_: Exception) {
        false
    }

    @Test(timeout = 900_000) fun transcriptionFromStartToFinish() {
        // the app always loads its native code first (Transcriber, Models): so does this
        assertTrue(Native.available(context))
        val model = File(Models.dir(context), "english-39.bin")
        if (!model.exists() && !asset("english-39.bin", model)) return
        val known = Models.KNOWN.first { it.id == "english-39" }
        assertEquals(known.bytes, model.length())
        assertEquals(known.sha256, Models.sha256(model))
        Models.use(context, "english-39")
        assertEquals("english-39", Models.current(context)?.id)

        // straight through the native code: the quick window FUTO's models are made for
        val wav = File(context.cacheDir, "jfk.wav")
        assertTrue(asset("jfk.wav", wav))
        val pcm = java.nio.ByteBuffer.wrap(wav.readBytes(), 44, wav.length().toInt() - 44).order(java.nio.ByteOrder.LITTLE_ENDIAN).asShortBuffer()
        val samples = FloatArray(pcm.remaining()) { pcm.get(it) / 32768f }
        log("loading the model")
        val h = Native.whisperLoad(model.absolutePath)
        log("transcribing with the native code")
        assertTrue(h != 0L)
        val text = Native.whisperTranscribe(h, samples, Native.threads(), (samples.size + 319) / 320 + 128, null)
        Native.whisperFree(h)
        assertTrue(text, text.contains("country", ignoreCase = true))

        // the whole way the app does it: a recording's file is read, cut into pieces, queued, transcribed and saved
        val store = RecStore.get(context)
        val dest = File(store.dir, "device-jfk.wav")
        wav.copyTo(dest, overwrite = true)
        val r = RecStore.Recording(id = "device-jfk", name = "JFK", file = dest.name, ext = "wav", seconds = 11, made = System.currentTimeMillis(), size = dest.length())
        store.put(r)
        log("transcribing through the app")
        Transcriber.transcribeFile(context, r, dest)
        val until = System.currentTimeMillis() + 600_000
        while (Transcriber.busy(context, r.id) && System.currentTimeMillis() < until) Thread.sleep(500)
        val lines = store.get(r.id)!!.transcript
        assertTrue("lines: $lines", lines.isNotEmpty())
        assertTrue(Transcript.text(lines), Transcript.text(lines).contains("country", ignoreCase = true))
        assertTrue(lines.all { it.end <= 12_000 })
        store.delete(r.id)
    }
}
