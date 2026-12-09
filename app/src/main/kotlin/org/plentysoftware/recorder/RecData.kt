package org.plentysoftware.recorder

import android.content.Context
import android.net.Uri
import androidx.documentfile.provider.DocumentFile
import org.json.JSONArray
import org.json.JSONObject
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.InputStream
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import java.util.UUID
import java.util.zip.ZipEntry
import java.util.zip.ZipInputStream
import java.util.zip.ZipOutputStream

/**
 * Your data: your recordings, with their names and details, in one .zip (Export, Move to a new phone). Recordings
 * only on your server are fetched first, so nothing's left out. Ones shared with you stay theirs: they aren't in it.
 * The file is made in storage a piece at a time and read back the same way, so a library of long WAV or FLAC
 * recordings is fine (as long as there's room).
 */
object RecData : PlentyDataSource {
    override val appName = "Plenty Voice Recorder"
    override val kind = "recordings"

    private val RAW = setOf("wav", "wave", "aif", "aiff", "pcm")

    private const val ID = "^[A-Za-z0-9_-]{1,64}$"

    private fun mine(context: Context) = RecStore.get(context).all().filter { it.owner.isEmpty() }

    override fun export(context: Context): PlentyExport {
        val store = RecStore.get(context)
        val list = withAudio(context, mine(context))
        val file = org.plentysoftware.share.PlentyFiles.temp(context, ".zip")
        try {
            file.outputStream().buffered(256 * 1024).use { pack(store, list, copy = false, it) }
        } catch (e: Exception) {
            file.delete()
            throw e
        }
        return PlentyExport("plenty-voice-recorder-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".zip", "application/zip", file)
    }

    /** "12 recordings, 340 MB": on Choose what to export's card. */
    override fun partLine(context: Context, part: String): String {
        val list = mine(context)
        val n = context.resources.getQuantityString(R.plurals.rec_recordings, list.size, list.size)
        return if (list.isEmpty()) n else "$n, " + android.text.format.Formatter.formatShortFileSize(context, list.sumOf { it.size })
    }

    override fun partSize(context: Context, part: String): Long = mine(context).sumOf { it.size }

    /**
     * One recording, packed in a file to send to someone nearby (it arrives there as a new recording of theirs, at full
     * quality, with its description, transcript and markers). Where it was made stays here: that's yours alone.
     */
    fun packOne(context: Context, r: RecStore.Recording): File {
        val file = org.plentysoftware.share.PlentyFiles.temp(context, ".zip")
        try {
            file.outputStream().buffered(256 * 1024).use { pack(RecStore.get(context), listOf(r), copy = true, it) }
        } catch (e: Exception) {
            file.delete()
            throw e
        }
        return file
    }

    /**
     * The recordings with their audio on the phone: ones only on your server are fetched now (joined only). Call
     * away from the main thread.
     */
    fun withAudio(context: Context, list: List<RecStore.Recording>): List<RecStore.Recording> {
        val store = RecStore.get(context)
        val joined = org.plentysoftware.connect.Connect.client(context).isJoined
        return list.mapNotNull { r ->
            if (store.fileOf(r) == null && joined && r.hash.isNotEmpty()) {
                try {
                    RecSync.fetchAudio(context, r)
                } catch (_: Exception) {
                }
            }
            store.get(r.id)?.takeIf { store.fileOf(it) != null }
        }
    }

    private fun pack(store: RecStore, list: List<RecStore.Recording>, copy: Boolean, out: java.io.OutputStream) {
        ZipOutputStream(out).use { z ->
            val json = JSONArray()
            list.forEach { r ->
                val f = store.fileOf(r) ?: return@forEach
                val name = "recordings/" + RecStore.fileName(r.id, r.ext)
                // WAV is raw sound and squeezes a lot (a lecture can halve): small matters, because a locked export is
                // held in memory. m4a, mp3, ogg, opus and FLAC are already squeezed: quick rather than small.
                z.setLevel(if (r.ext.lowercase(Locale.US) in RAW) java.util.zip.Deflater.BEST_COMPRESSION else java.util.zip.Deflater.BEST_SPEED)
                z.putNextEntry(ZipEntry(name))
                f.inputStream().use { it.copyTo(z) }
                z.closeEntry()
                json.put(RecStore.data(r).put("id", r.id).put("audio", name).also { if (copy) it.remove("place") })
            }
            // the list last: an import finds it in its first look through, then takes each sound in a second
            z.putNextEntry(ZipEntry("recordings.json"))
            z.write(JSONObject().put("app", "recorder").put("copy", copy).put("recordings", json).toString(2).toByteArray())
            z.closeEntry()
        }
    }

    /**
     * The same as [import], from a file in storage (Move your data, Import, a phone nearby): each sound is copied
     * straight out of the .zip, so it can be any size.
     */
    override fun importFile(context: Context, file: File, name: String?): String? {
        val zip = try {
            java.util.zip.ZipFile(file)
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.rec_not_backup))
        }
        return zip.use { z ->
            val top = try {
                z.getEntry("recordings.json")?.let { e -> z.getInputStream(e).use { JSONObject(String(readAtMost(it, 8L * 1024 * 1024))) } }
            } catch (_: Exception) {
                null
            } ?: throw IllegalArgumentException(context.getString(R.string.rec_not_backup))
            val list = top.optJSONArray("recordings") ?: throw IllegalArgumentException(context.getString(R.string.rec_not_backup))
            val dir = RecStore.get(context).dir
            val incoming = ArrayList<Pair<JSONObject, File>>()
            try {
                for (i in 0 until list.length()) {
                    val o = list.optJSONObject(i) ?: continue
                    val entry = o.optString("audio").takeIf { it.startsWith("recordings/") && !it.contains("..") }?.let { z.getEntry(it) } ?: continue
                    val tmp = File(dir, "import-${UUID.randomUUID()}.part")
                    incoming.add(o to tmp)
                    z.getInputStream(entry).use { input -> tmp.outputStream().use { copyAtMost(input, it, dir.usableSpace - Recorder.ROOM_TO_KEEP) } }
                }
                val n = add(context, incoming, copy = top.optBoolean("copy"))
                context.getString(R.string.rec_imported, context.resources.getQuantityString(R.plurals.rec_recordings, n, n))
            } finally {
                incoming.forEach { it.second.delete() }
            }
        }
    }

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        // 1. the list (at most 8 MB of it)
        var listJson: String? = null
        ZipInputStream(bytes.inputStream()).use { z ->
            while (true) {
                val e = z.nextEntry ?: break
                if (e.name == "recordings.json") {
                    listJson = String(readAtMost(z, 8L * 1024 * 1024))
                    break
                }
            }
        }
        val top = try {
            listJson?.let { JSONObject(it) }
        } catch (_: Exception) {
            null
        } ?: throw IllegalArgumentException(context.getString(R.string.rec_not_backup))
        val list = top.optJSONArray("recordings") ?: throw IllegalArgumentException(context.getString(R.string.rec_not_backup))
        val wanted = HashMap<String, JSONObject>() // the sound's name in the .zip -> its recording
        for (i in 0 until list.length()) {
            val o = list.optJSONObject(i) ?: continue
            val audio = o.optString("audio").takeIf { it.isNotEmpty() } ?: continue
            wanted[audio] = o
        }
        // 2. each sound, straight to a file (never more than the phone has room for)
        val incoming = ArrayList<Pair<JSONObject, File>>()
        val dir = RecStore.get(context).dir
        try {
            ZipInputStream(bytes.inputStream()).use { z ->
                while (true) {
                    val e = z.nextEntry ?: break
                    val o = wanted.remove(e.name) ?: continue
                    val tmp = File(dir, "import-${UUID.randomUUID()}.part")
                    incoming.add(o to tmp)
                    tmp.outputStream().use { copyAtMost(z, it, dir.usableSpace - Recorder.ROOM_TO_KEEP) }
                }
            }
            return context.getString(R.string.rec_imported, add(context, incoming.map { (o, f) -> o to f }, copy = top.optBoolean("copy")).let {
                context.resources.getQuantityString(R.plurals.rec_recordings, it, it)
            })
        } finally {
            incoming.forEach { it.second.delete() } // added ones were moved; anything left was skipped
        }
    }

    /**
     * Adds recordings whose sound is in [files] (moved into the recordings folder), with their details. Ones already
     * here (the same id, or the same name, time and length) are left out. A [copy] (sent nearby), or an id that
     * isn't one of ours, gets a new id. Returns how many were added.
     */
    internal fun add(context: Context, files: List<Pair<JSONObject, File>>, copy: Boolean): Int {
        val store = RecStore.get(context)
        var added = 0
        files.forEach { (o, f) ->
            if (!f.exists() || f.length() == 0L) return@forEach
            val have = store.all()
            val given = o.optString("id")
            val id = if (copy || !given.matches(Regex(ID))) UUID.randomUUID().toString() else given
            val seconds = o.optInt("seconds").takeIf { it > 0 } ?: RecStore.durationOf(f) ?: 0
            val name = RecStore.cleanName(o.optString("name")).ifEmpty { store.nextName(context.getString(R.string.rec_recording_word)) }
            val made = o.optLong("made").takeIf { it > 0 } ?: f.lastModified()
            if (have.any { it.id == id } || have.any { it.name == name && it.made == made && it.seconds == seconds }) return@forEach
            val ext = RecStore.safeExt(o.optString("ext", "m4a"))
            val fname = RecStore.fileName(id, ext)
            if (!f.renameTo(File(store.dir, fname))) return@forEach
            store.put(RecStore.withDetails(RecStore.Recording(id = id, name = name, file = fname, ext = ext, seconds = seconds, made = made,
                size = File(store.dir, fname).length()), o).copy(name = name))
            added++
        }
        if (added > 0) org.plentysoftware.connect.ConnectSync.soon(context)
        return added
    }

    private fun readAtMost(input: InputStream, max: Long): ByteArray {
        val out = ByteArrayOutputStream()
        copyAtMost(input, out, max)
        return out.toByteArray()
    }

    /** Copies, stopping with a plain-words message past [max] bytes (a damaged or made-up file, or no room). */
    internal fun copyAtMost(input: InputStream, out: java.io.OutputStream, max: Long): Long {
        val buf = ByteArray(64 * 1024)
        var total = 0L
        while (true) {
            val n = input.read(buf)
            if (n < 0) break
            total += n
            if (total > max) throw IllegalStateException("There isn't room on this phone for all of it. Free up some space and try again.")
            out.write(buf, 0, n)
        }
        return total
    }
}

/**
 * Backups and moving, for any number of recordings: each saved as an ordinary sound file in a folder you pick
 * (on the phone, an SD card or a USB stick, or a cloud app's folder), with a recordings.json of their details,
 * and added back from one. Any sound files in a folder can be added too. Nothing is held in memory.
 */
object RecFolder {
    class Result(val done: Int, val missing: Int)

    /** Saves your recordings into a new folder inside [tree]. Call away from the main thread. */
    fun save(context: Context, tree: Uri): Result {
        val store = RecStore.get(context)
        val root = DocumentFile.fromTreeUri(context, tree) ?: throw IllegalStateException(context.getString(R.string.rec_folder_cant))
        val folderName = context.getString(R.string.rec_folder_name, SimpleDateFormat("yyyy-MM-dd HHmm", Locale.US).format(Date()))
        val folder = root.createDirectory(folderName) ?: throw IllegalStateException(context.getString(R.string.rec_folder_cant))
        val mine = store.all().filter { it.owner.isEmpty() }
        val list = RecData.withAudio(context, mine)
        val used = HashSet<String>()
        val json = JSONArray()
        list.forEach { r ->
            val f = store.fileOf(r) ?: return@forEach
            val day = SimpleDateFormat("yyyy-MM-dd HHmm", Locale.US).format(Date(r.made))
            var base = "${r.name.replace(Regex("[\\\\/:*?\"<>|]"), "_").take(60).ifBlank { "Recording" }} ($day)"
            var n = 2
            while ("$base.${r.ext}".lowercase() in used) base = "${base.substringBeforeLast(" #")} #${n++}"
            val fileName = "$base.${r.ext}"
            used.add(fileName.lowercase())
            val doc = folder.createFile(mime(r.ext), fileName) ?: return@forEach
            context.contentResolver.openOutputStream(doc.uri)?.use { out -> f.inputStream().use { it.copyTo(out, 64 * 1024) } } ?: return@forEach
            // the name the folder really gave it (some add their own extension)
            json.put(RecStore.data(r).put("id", r.id).put("audio", doc.name ?: fileName))
        }
        folder.createFile("application/json", "recordings.json")?.let { doc ->
            context.contentResolver.openOutputStream(doc.uri)?.use { it.write(JSONObject().put("app", "recorder").put("copy", false).put("recordings", json).toString(2).toByteArray()) }
        }
        return Result(json.length(), mine.size - json.length())
    }

    /**
     * Adds the recordings in a folder: one saved by [save] (with their names, notes and stars), or any sound files
     * (named after the file). Ones already here are left out. Call away from the main thread.
     */
    fun add(context: Context, tree: Uri): Result {
        val store = RecStore.get(context)
        val folder = DocumentFile.fromTreeUri(context, tree) ?: throw IllegalStateException(context.getString(R.string.rec_folder_cant))
        val children = folder.listFiles().filter { it.isFile }
        val details = HashMap<String, JSONObject>()
        children.firstOrNull { it.name == "recordings.json" }?.let { doc ->
            try {
                val text = context.contentResolver.openInputStream(doc.uri)?.use { String(it.readNBytesCompat(8 * 1024 * 1024)) }
                val a = JSONObject(text ?: "{}").optJSONArray("recordings") ?: JSONArray()
                for (i in 0 until a.length()) a.optJSONObject(i)?.let { o -> o.optString("audio").takeIf { it.isNotEmpty() }?.let { details[it] = o } }
            } catch (_: Exception) {
            }
        }
        var added = 0
        var skipped = 0
        children.filter { it.name != "recordings.json" }.forEach { doc ->
            val name = doc.name ?: return@forEach
            val ext = name.substringAfterLast('.', "").lowercase()
            if (RecStore.safeExt(ext) != ext) return@forEach // not a sound file
            val o = details[name] ?: JSONObject().put("name", name.substringBeforeLast('.')).put("ext", ext).put("made", doc.lastModified())
            val tmp = File(store.dir, "import-${UUID.randomUUID()}.part")
            try {
                if (doc.length() > store.dir.usableSpace - Recorder.ROOM_TO_KEEP) throw IllegalStateException(context.getString(R.string.rec_no_room))
                context.contentResolver.openInputStream(doc.uri)?.use { input -> tmp.outputStream().use { RecData.copyAtMost(input, it, store.dir.usableSpace - Recorder.ROOM_TO_KEEP) } }
                if (RecStore.durationOf(tmp) == null) { skipped++; return@forEach } // not a sound file after all
                added += RecData.add(context, listOf(o to tmp), copy = false)
            } finally {
                tmp.delete()
            }
        }
        return Result(added, skipped)
    }

    private fun mime(ext: String) = when (ext) {
        "mp3" -> "audio/mpeg"
        "ogg", "oga", "opus" -> "audio/ogg"
        "wav" -> "audio/wav"
        "flac" -> "audio/flac"
        "3gp" -> "audio/3gpp"
        "amr" -> "audio/amr"
        "webm" -> "audio/webm"
        "aac" -> "audio/aac"
        else -> "audio/mp4"
    }

    private fun InputStream.readNBytesCompat(max: Int): ByteArray {
        val out = ByteArrayOutputStream()
        RecData.copyAtMost(this, out, max.toLong())
        return out.toByteArray()
    }
}

class RecApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        org.plentysoftware.share.PlentyData.app = RecData
        // scheduled backups (Settings › Backups): the same export as Your data's
        org.plentysoftware.share.PlentyBackups.schedule(this)
        // the recycle bin puts deleted recordings back, with their audio
        org.plentysoftware.bin.PlentyBin.restorers[RecStore.BIN] = { c, e -> RecStore.get(c).restoreFromBin(org.json.JSONObject(e.data)) }
        // this app's own settings (how it records, transcription, playing) go in settings files, Export everything and
        // Move with the shared ones. Not "plenty_recorder_models" (names of model files on this phone) or
        // "plenty_recorder_sync" (this phone's own sync notes).
        // Each with its default and kind, so they reach a new phone. Not "model" (which model file on this phone).
        org.plentysoftware.settings.PlentySettingsFile.addFile("plenty_recorder", mapOf(
            "quality" to "high", "format" to RecFormat.M4A.id, "rate" to RecFormat.DEFAULT_RATE, "channels" to 1,
            "mic" to Mics.AUTO, "noise" to false, "agc" to false, "screen_on" to false, "start_now" to false,
            "location" to false, "transcription" to false, "asked_transcription" to false, "transcribe_on_start" to true,
            "skip_silence" to false, "speed" to 1f, "filter" to "all",
        ))
        // saving where recordings are made needs this phone's location permission: a file can switch it off, never on
        org.plentysoftware.settings.PlentySettingsFile.protect("plenty_recorder", "location", false)
        // which transcription model file this phone has is this phone's own
        org.plentysoftware.settings.PlentySettingsFile.phoneOnly("plenty_recorder", "model")
        org.plentysoftware.settings.PlentySettingsRules.appTextRules += mapOf(
            "quality" to { v: String -> v in setOf("high", "standard") },
            "format" to { v: String -> RecFormat.entries.any { it.id == v } },
            "mic" to { v: String -> v in setOf(Mics.AUTO, "builtin", "wired", "usb", "bluetooth") },
            "filter" to { v: String -> v in setOf("all", "starred") },
        )
        // what each permission is for, in this app's words (Settings, Permissions)
        org.plentysoftware.settings.PlentyPermissions.why = mapOf(
            org.plentysoftware.settings.PlentyPermissions.MICROPHONE to getString(R.string.rec_perm_microphone_why),
            org.plentysoftware.settings.PlentyPermissions.LOCATION to getString(R.string.rec_perm_location_why),
            org.plentysoftware.settings.PlentyPermissions.NOTIFICATIONS to getString(R.string.rec_perm_notifications_why),
            org.plentysoftware.settings.PlentyPermissions.CAMERA to getString(R.string.rec_perm_camera_why),
        )
        // the home screen's Record button and the quick settings tile live with the look (Settings, Make it yours)
        org.plentysoftware.settings.SharedPages.makeItYoursExtras = { c -> RecSettingsActivity.shortcutSections(c) }
        // your other phone, and a folder (Settings, Plenty Connect, Other ways to sync)
        org.plentysoftware.sync.PlentySync.register(this, RecPhoneSync)
        org.fossify.commons.helpers.ensureBackgroundThread {
            val store = RecStore.get(this)
            // a change here: a short round with your other phone, if one's paired (nothing happens otherwise)
            store.onChange { org.plentysoftware.sync.PlentySync.soon(this) }
            store.tidyBin()
            // a recording the app was closed in the middle of: kept if it plays
            if (store.tidyFiles() > 0) org.plentysoftware.connect.ConnectSync.soon(this)
            // transcription that hadn't finished when the app was closed carries on
            if (Transcriber.pendingAll(this) > 0) Transcriber.start(this)
        }
        // before the first-time setup's "Use Plenty Connect?" can run it
        org.plentysoftware.connect.ConnectSync.register(this) { c, force, done -> RecSync.maybeSync(c, force, done) }
        org.plentysoftware.connect.Connect.onLeft = { c -> RecSync.forget(c) }
        org.plentysoftware.welcome.PlentyWelcome.connectKinds = listOf(RecSync.RECORDINGS to getString(R.string.rec_sync_kind))
    }
}
