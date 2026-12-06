package org.plentysoftware.recorder

import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** What goes to Plenty Connect 0.20.0, which keeps details a phone leaves out: taking one off is sent as null. */
class RecServerDataTest {
    private fun rec(owner: String = "", transcript: List<Line> = emptyList(), markers: List<Long> = emptyList(), place: String = "") =
        RecStore.Recording(id = "r1", name = "Talk", file = "", seconds = 10, made = 1, size = 5, owner = owner,
            transcript = transcript, markers = markers, place = place, format = "wav", rate = 48_000, channels = 1)

    @Test fun aTranscriptOrMarkersTakenOffAreSentAsNull() {
        val o = RecStore.forServer(rec())
        assertTrue(o.has("transcript") && o.isNull("transcript"))
        assertTrue(o.has("markers") && o.isNull("markers"))
        // details that are never taken off are left as they are
        assertEquals("wav", o.getString("format"))
        assertFalse(o.has("author"))
    }

    @Test fun aTranscriptAndMarkersGoAsThemselves() {
        val o = RecStore.forServer(rec(transcript = listOf(Line(0, 900, "Hello")), markers = listOf(500L)))
        assertEquals("Hello", o.getJSONArray("transcript").getJSONArray(0).getString(2))
        assertEquals(500L, o.getJSONArray("markers").getLong(0))
    }

    @Test fun onlyTheOwnerSendsWhereItWasMade() {
        assertEquals("1.00000,2.00000", RecStore.forServer(rec(place = "1.00000,2.00000")).getString("place"))
        // someone it's shared with (who can edit) never sends it, so they can't wipe or change it
        assertFalse(RecStore.forServer(rec(owner = "p_sam", place = "1.00000,2.00000")).has("place"))
    }

    @Test fun nullDetailsReadAsNone() {
        val o = JSONObject().put("name", "Talk").put("transcript", JSONObject.NULL).put("markers", JSONObject.NULL)
            .put("author", JSONObject.NULL).put("device", JSONObject.NULL).put("place", JSONObject.NULL).put("format", JSONObject.NULL)
        val r = RecStore.withDetails(rec(transcript = listOf(Line(0, 1, "x")), markers = listOf(1L)), o)
        assertTrue(r.transcript.isEmpty())
        assertTrue(r.markers.isEmpty())
        assertEquals("", r.author)
        assertEquals("", r.device)
        assertEquals("", r.place)
        assertEquals("", r.format)
    }

    @Test fun whatWasSentComesBackTheSame() {
        val r = rec(transcript = listOf(Line(0, 900, "Hello")), markers = listOf(500L))
        val back = RecStore.withDetails(rec(), JSONObject(RecStore.forServer(r).toString()))
        assertEquals(r.transcript, back.transcript)
        assertEquals(r.markers, back.markers)
        assertEquals("wav", back.format)
    }
}
