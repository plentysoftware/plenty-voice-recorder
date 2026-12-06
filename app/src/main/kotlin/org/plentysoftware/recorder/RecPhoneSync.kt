package org.plentysoftware.recorder

import android.content.Context
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonPrimitive
import org.json.JSONObject
import org.plentysoftware.sync.FileRef
import org.plentysoftware.sync.PlentySyncSource
import java.io.File

/**
 * Sync with your other phone, or through a folder (Settings, Plenty Connect, Other ways to sync): your recordings with
 * their descriptions, transcripts and markers, and their sound at full quality (any format; a long WAV or FLAC can be
 * gigabytes, so each file says how big it is and comes in pieces over as many rounds as it takes).
 *
 * Only your own recordings go: not ones kept on this phone only, and not ones someone shared with you (those come from
 * Plenty Connect to every phone of yours anyway). Each keeps the same id on both phones, the id Plenty Connect knows it
 * by too, so a recording that reaches a phone both ways is one recording. Where it was made goes too: paired phones are
 * your own.
 */
object RecPhoneSync : PlentySyncSource {
    override val collections = listOf(RecSync.RECORDINGS)

    private fun mine(r: RecStore.Recording) = !r.deleted && r.owner.isEmpty() && !r.local

    /** A recording as it goes to your other phone: what Plenty Connect gets, naming its sound by its SHA-256, and its id. */
    fun phoneData(store: RecStore, r: RecStore.Recording): JSONObject? {
        val sha = store.shaOf(r).ifEmpty { return null }
        return RecStore.data(r).put("file", sha).put("id", r.id)
    }

    override fun records(context: Context, collection: String): Map<String, JsonObject> {
        if (collection != RecSync.RECORDINGS) return emptyMap()
        val store = RecStore.get(context)
        val out = LinkedHashMap<String, JsonObject>()
        store.all().filter { mine(it) }.forEach { r ->
            val o = phoneData(store, r) ?: return@forEach
            (Json.parseToJsonElement(o.toString()) as? JsonObject)?.let { out[r.id] = it }
        }
        return out
    }

    override fun include(context: Context, collection: String, localId: String, data: JsonObject): Boolean =
        RecStore.get(context).get(localId)?.let { mine(it) } == true

    /** The id Plenty Connect knows it by: a recording's own id is the same on every phone and on the server. */
    override fun sharedIdOf(context: Context, collection: String, localId: String, data: JsonObject): String = localId

    override fun write(context: Context, collection: String, localId: String?, data: JsonObject): String? {
        if (collection != RecSync.RECORDINGS) return null
        val id = RecStore.get(context).fromPhone(localId, JSONObject(data.toString())) ?: return null
        // up to your server too, if you're on one (its sound goes once it's here)
        org.plentysoftware.connect.ConnectSync.soon(context)
        return id
    }

    override fun delete(context: Context, collection: String, localId: String) {
        val store = RecStore.get(context)
        val r = store.get(localId) ?: return
        if (!mine(r)) return
        android.os.Handler(android.os.Looper.getMainLooper()).post { if (Player.currentId == localId) Player.stop() }
        Transcriber.stop(context, localId)
        // to the recycle bin for 30 days, with its sound, the same as deleting it here
        store.delete(localId)
        org.plentysoftware.connect.ConnectSync.soon(context)
    }

    override fun files(context: Context, collection: String, data: JsonObject): List<FileRef> {
        val sha = RecStore.safeHash((data["file"])?.jsonPrimitive?.contentOrNull).ifEmpty { return emptyList() }
        val size = (data["size"])?.jsonPrimitive?.contentOrNull?.toLongOrNull()?.takeIf { it > 0 } ?: -1L
        val ext = RecStore.safeExt((data["ext"])?.jsonPrimitive?.contentOrNull)
        return listOf(FileRef(sha, size, (RecFormat.ofExt(ext) ?: RecFormat.M4A).mime))
    }

    override fun openFile(context: Context, collection: String, ref: FileRef) = RecStore.get(context).fileWithSha(ref.hash)?.inputStream()

    override fun saveFile(context: Context, collection: String, ref: FileRef, file: File): Boolean = RecStore.get(context).soundArrived(ref.hash, file)
}
