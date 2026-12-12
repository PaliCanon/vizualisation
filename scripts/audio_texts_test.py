"""The list of the texts with a recording on audio.palicanon.app (task 029).

Tests `scripts/audio_texts.py` on a small catalogue, and that the committed
`app/src/map/audio_texts.txt` is what the script renders from its own
header: sorted, unique, one uid per line. No network: the catalogue is
read by hand, never by CI.

Mutations it catches: `listed` without the intersection with the map (a
uid off the map kept) or unsorted, a range counted twice, a header line
changed or missing, a committed list edited by hand out of order.

  python3 scripts/audio_texts_test.py
"""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))

import audio_texts  # noqa: E402

COMMITTED = audio_texts.ROOT / audio_texts.OUT


class AudioTexts(unittest.TestCase):
    def test_a_range_is_one_text_and_a_text_off_the_map_is_left_out(self):
        catalogue = {
            "schema": 1,
            "generated_at": "2026-11-27T17:07:05Z",
            "collections": [
                {"id": "sn", "groups": [
                    {"id": "sn12", "suttas": [{"uid": "sn12.72-81"}, {"uid": "sn12.1"}]},
                    {"id": "sn12-bis", "suttas": [{"uid": "sn12.72-81"}]},
                ]},
                {"id": "an", "groups": [{"id": "an4", "suttas": [{"uid": "an4.106"}, {"uid": "an1.1-10"}]}]},
            ],
        }
        graphs = [
            {"nodes": [["sn12.72-81", "SN 12.72-81"], ["an1.1-10", "AN 1.1-10"]]},
            {"nodes": [["sn12.1", "SN 12.1"], ["sn12.72-81", "SN 12.72-81"], ["dn1", "DN 1"]]},
        ]
        uids = audio_texts.listed(audio_texts.audio_uids(catalogue), audio_texts.map_uids(graphs))
        self.assertEqual(uids, ["an1.1-10", "sn12.1", "sn12.72-81"])

    def test_render_has_the_header_then_one_uid_per_line(self):
        self.assertEqual(
            audio_texts.render("2026-11-27T17:07:05Z", "2026-12-12", ["dn7", "mn1"]),
            "# The texts with a recording on audio.palicanon.app, written by scripts/audio_texts.py.\n"
            "# source: https://media.palicanon.app/catalogue.json\n"
            "# generated_at: 2026-11-27T17:07:05Z\n"
            "# read: 2026-12-12\n"
            "dn7\n"
            "mn1\n",
        )

    def test_the_committed_list_is_what_render_gives(self):
        text = COMMITTED.read_text(encoding="utf-8")
        lines = text.splitlines()
        header = [line for line in lines if line.startswith("#")]
        body = [line for line in lines if not line.startswith("#")]
        self.assertEqual(len(header), 4)
        fields = dict(line[2:].split(": ", 1) for line in header[1:])
        self.assertEqual(audio_texts.render(fields["generated_at"], fields["read"], body), text)
        self.assertEqual(body, sorted(set(body)))


if __name__ == "__main__":
    unittest.main()
