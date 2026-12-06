package org.plentysoftware.recorder

import android.content.Context
import org.plentysoftware.connect.Connect
import org.plentysoftware.connect.ConnectPull
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.booleanOrNull
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import org.fossify.commons.helpers.ensureBackgroundThread
import org.json.JSONObject
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean

/**
 * Your recordings on Plenty Connect: each one's audio goes up as a file, then its name and details. Recordings from
 * your other phones show here too, and their audio comes down the first time you play one. Each is private to you
 * unless you share it (with the household or some people, each able to edit or only view); ones shared with you
 * show here too. Ones kept on this phone only never go up.
 */
object RecSync {
    const val RECORDINGS = "recordings"
    /** The most the server takes for one file (4 GB). */
    const val MAX_UPLOAD = 4L * 1024 * 1024 * 1024 - 1
    private const val EVERY = 60 * 1000L
    private val running = AtomicBoolean(false)

    fun maybeSync(context: Context, force: Boolean = false, done: ((String?) -> Unit)? = null) {
        val app = context.applicationContext
        val client = Connect.client(app)
        if (!client.isJoined || (!force && System.currentTimeMillis() - Connect.lastSync(app) < EVERY) || !running.compareAndSet(false, true)) {
            done?.invoke(null)
            return
        }
        ensureBackgroundThread {
            val problem = try {
                if (Connect.sends(app, RECORDINGS)) syncOnce(app)
                Connect.setLastSync(app, System.currentTimeMillis())
                null
            } catch (e: Exception) {
                e.message ?: e.javaClass.simpleName
            } finally {
                running.set(false)
            }
            Connect.setLastProblem(app, problem)
            done?.invoke(problem)
        }
    }

    private fun syncOnce(context: Context) {
        val client = Connect.client(context)
        val store = RecStore.get(context)
        // 0. after a reinstall or on a new phone: your own things back first (see Restore below)
        org.plentysoftware.connect.ConnectRestore.run(context, client, Restore(context))
        // 1. audio first, so each record can name its file. One that won't go (the server's full, say) doesn't hold
        // up the others or the rest of the sync: it's tried again next time, and the first problem is shown.
        var problem: Exception? = null
        // each recording the server didn't keep, in plain words with its name (see the end)
        val refused = ArrayList<String>()
        store.allRaw().filter { it.dirty && !it.deleted && !it.local && it.owner.isEmpty() && it.hash.isEmpty() }.forEach { r ->
            val f = store.fileOf(r) ?: return@forEach
            if (f.length() > MAX_UPLOAD) return@forEach
            try {
                // encrypted on the way, in 4 MB pieces once it's over 8 MB: a dropped connection loses at most one, and
                // the next sync carries on from where the server got to
                val hash = client.uploadFile(f, (r.kind ?: RecFormat.M4A).mime)
                RecStore.safeHash(hash).takeIf { it.isNotEmpty() }?.let { store.setHash(r.id, it) }
            } catch (e: org.plentysoftware.connect.ConnectClient.ConnectException) {
                if (e.code == "unreachable" || e.code == "not-joined") throw e // nothing else will go either
                if (problem == null) problem = e
            } catch (e: OutOfMemoryError) {
                if (problem == null) problem = IllegalStateException(context.getString(R.string.rec_too_big))
            }
        }
        // 2. the records. Not "last one wins": a clash with another phone's change (or a household member's, on
        // one shared with edit) comes back with the server's copy, the two are merged detail by detail (RecMerge),
        // and the merge goes up straight away.
        // ones kept on this phone only never go up (one that was up before is taken off the server)
        repeat(2) { pass ->
            batches(store.allRaw().filter { it.dirty && (it.deleted || it.hash.isNotEmpty() || (it.local && it.rev > 0)) && !(it.local && it.rev == 0L) }).forEach { batch ->
                val sent = batch.map { r -> RecStore.forServer(r).toString() }
                val body = buildJsonObject {
                    // the second pass sends what was merged: on top of the server's copy, so it goes
                    put("lastWins", pass == 1)
                    put("changes", JsonArray(batch.mapIndexed { i, r ->
                        buildJsonObject {
                            put("c", RECORDINGS)
                            put("id", r.id)
                            put("base", r.rev)
                            if (r.owner.isEmpty()) put("share", r.share) // only the owner says who it's shared with
                            put("deleted", r.deleted || r.local)
                            if (!r.deleted && !r.local) put("data", Json.parseToJsonElement(sent[i]))
                        }
                    }))
                }
                val results = client.call("POST", "/api/v1/sync", body).jsonObject["results"]?.jsonArray ?: JsonArray(emptyList())
                results.forEachIndexed { i, e ->
                    val o = e.jsonObject
                    val r = batch.getOrNull(i) ?: return@forEachIndexed
                    val error = o["error"]?.jsonPrimitive?.contentOrNull
                    when {
                        o["ok"]?.jsonPrimitive?.booleanOrNull == true -> store.markSent(r.id, o["rev"]?.jsonPrimitive?.longOrNull ?: r.rev, r.hash, sent[i])
                        o["conflict"]?.jsonPrimitive?.booleanOrNull == true -> clash(store, r, o["current"] as? JsonObject, sent[i])
                        r.owner.isNotEmpty() -> {
                            store.refused(r.id)
                            ConnectPull(context, client, "recorder").reset()
                        }
                        // yours, but the server has that id as someone else's (you imported their export, or were
                        // sent it nearby): it goes up again as a new recording of your own
                        error == "taken" || error == "bad" -> store.rekey(r.id)
                        // too big to keep (a very long transcript), or your space on the server is full: said in plain
                        // words, and tried again next time
                        error == "too-big" || error == "full" ->
                            refused += context.getString(if (error == "too-big") R.string.rec_record_too_big else R.string.rec_server_full, r.name)
                        // anything else the server didn't keep (private only, say): its own words, or plain ones for its code
                        error != null -> {
                            val p = org.plentysoftware.connect.ConnectProblem.of(o, r.id, RECORDINGS, "")
                            val why = p?.words ?: org.plentysoftware.connect.ConnectProblem.wordsFor(error)
                            refused += if (r.name.isBlank()) why else context.getString(R.string.rec_sync_named, r.name, why)
                        }
                    }
                }
            }
        }
        // 3. from your other phones, and the household's shared with you
        val me = client.personId
        // 0.1 skipped everyone else's: from the start once, so ones already shared with you come too
        val flags = context.getSharedPreferences("plenty_recorder_sync", Context.MODE_PRIVATE)
        if (!flags.getBoolean("pulled_v02", false)) {
            ConnectPull(context, client, "recorder").reset()
            flags.edit().putBoolean("pulled_v02", true).apply()
        }
        ConnectPull(context, client, "recorder").pull(listOf(RECORDINGS)) { changes ->
            changes.forEach { ch ->
                val owner = if (me == null || ch.owner == me) "" else ch.owner
                store.fromServer(ch.id, ch.rev, ch.deleted, ch.data?.let { JSONObject(it.toString()) }, owner, ch.share)
            }
        }
        // the first recording the server didn't keep, by name, and how many more (after anything that stopped a file)
        if (problem == null && refused.isNotEmpty()) {
            val more = refused.size - 1
            problem = IllegalStateException(refused[0] + if (more == 0) "" else " " + context.resources.getQuantityString(R.plurals.rec_sync_more, more, more))
        }
        problem?.let { throw it }
    }

    /**
     * The changes in groups the server takes in one go: at most 200, and well under its 8 MB a request (a long
     * transcript can be a few hundred KB).
     */
    private fun batches(list: List<RecStore.Recording>): List<List<RecStore.Recording>> {
        val out = ArrayList<List<RecStore.Recording>>()
        var cur = ArrayList<RecStore.Recording>()
        var size = 0L
        for (r in list) {
            val bytes = 300L + r.name.length + r.note.length + r.transcript.sumOf { it.text.length * 3L + 30 } + r.markers.size * 12L
            if (cur.isNotEmpty() && (cur.size >= 200 || size + bytes > 4_000_000)) {
                out.add(cur)
                cur = ArrayList()
                size = 0
            }
            cur.add(r)
            size += bytes
        }
        if (cur.isNotEmpty()) out.add(cur)
        return out
    }

    /** The server had a newer copy than this phone's change was made on: merge, or let a delete win. */
    private fun clash(store: RecStore, r: RecStore.Recording, current: JsonObject?, sent: String) {
        val rev = current?.get("rev")?.jsonPrimitive?.longOrNull ?: 0
        val goneThere = current == null || current["deleted"]?.jsonPrimitive?.booleanOrNull == true
        when {
            // deleted (or taken off the server) here: that goes, on top of whatever the server has
            r.deleted || r.local -> store.markRev(r.id, rev)
            // deleted on another phone while it was changed here: deleted it stays (the recycle bin there has it)
            goneThere && current != null -> store.fromServer(r.id, rev, true, null)
            // not on the server at all: sent again as new
            goneThere -> store.markRev(r.id, 0)
            else -> {
                val theirs = current!!["data"] as? JsonObject ?: return
                val base = try { r.base.takeIf { it.isNotEmpty() }?.let { Json.parseToJsonElement(it) as? JsonObject } } catch (_: Exception) { null }
                val merged = RecMerge.merge(base, Json.parseToJsonElement(sent) as JsonObject, theirs)
                store.merged(r.id, JSONObject(merged.toString()), rev, theirs.toString())
            }
        }
    }

    /**
     * Taking things back after a reinstall (ConnectRestore). Voice Recorder names each recording with an id of its
     * own (not the phone's device id), the same on every phone and every install, so a reinstall, the new app ID or a
     * new phone already gets every recording of yours back through the normal pull above, and nothing needs moving.
     * This only answers ConnectRestore's questions so it has nothing to do: every recording of this install's own
     * name is treated as here, and none is made again under another name (that would make a second copy).
     */
    private class Restore(private val context: Context) : org.plentysoftware.connect.ConnectRestore.App {
        override val collections = listOf(RECORDINGS)
        override fun isHere(change: ConnectPull.Change, localId: String) = true
        override fun restore(change: ConnectPull.Change): String? = null
    }

    /**
     * A recording that's only on the server: its audio, fetched now. Big ones come in parts, straight to a file.
     * Call away from the main thread.
     */
    fun fetchAudio(context: Context, r: RecStore.Recording): Boolean {
        // the server's name for it, or (one that came from your other phone, still on its way here) the name it'll have
        val hash = RecStore.safeHash(r.hash).ifEmpty { RecStore.safeHash(r.sha) }
        if (hash.isEmpty()) return false
        val client = Connect.client(context)
        val store = RecStore.get(context)
        // in parts for a big one, carrying on from what an earlier try got, and checked against its hash before it's used
        val dest = File(store.dir, "fetch-${r.id.replace(Regex("[^A-Za-z0-9_-]"), "_").take(60)}")
        client.downloadFile(hash, dest)
        store.gotAudioFile(r.id, dest)
        if (dest.exists()) dest.delete()
        return true
    }

    fun forget(context: Context) {
        RecStore.get(context).forgetServer()
        ConnectPull(context, Connect.client(context), "recorder").reset()
    }
}
