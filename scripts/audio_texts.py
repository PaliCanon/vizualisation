"""The texts of the map audio.palicanon.app has a recording of (task 029).

A text's panel links to its recording on audio.palicanon.app when there is
one. The map does not ask audio at run time: the list of the texts with a
recording is committed (`app/src/map/audio_texts.txt`) and read by
`map::audio` at build time, so a page never waits on another site and CI
never fetches. This script writes that list, by hand, from audio's
catalogue (`https://media.palicanon.app/catalogue.json`, downloaded
beforehand): the distinct `collections[].groups[].suttas[].uid` that are a
node of `public/graph.json` or `public/graph-sim.json`, sorted, after a `#`
header naming the source, the catalogue's `generated_at` and the day it
was read. A range such as `sn12.72-81` is one text.

  python3 -I scripts/audio_texts.py <catalogue.json> <read YYYY-MM-DD>
"""

import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
SOURCE = "https://media.palicanon.app/catalogue.json"
GRAPHS = ("public/graph.json", "public/graph-sim.json")
OUT = "app/src/map/audio_texts.txt"


def audio_uids(catalogue):
    """The distinct uids of the catalogue's suttas."""
    return {
        sutta["uid"]
        for collection in catalogue["collections"]
        for group in collection["groups"]
        for sutta in group["suttas"]
    }


def map_uids(graphs):
    """The uids of the graphs' nodes (`row[0]` of each `nodes` row)."""
    return {row[0] for graph in graphs for row in graph["nodes"]}


def listed(audio, on_map):
    """The uids both in `audio` and on the map, sorted."""
    return sorted(audio & on_map)


def render(generated_at, read_on, uids):
    """The list file: its `#` header, then one uid per line."""
    header = [
        "# The texts with a recording on audio.palicanon.app, written by scripts/audio_texts.py.",
        f"# source: {SOURCE}",
        f"# generated_at: {generated_at}",
        f"# read: {read_on}",
    ]
    return "".join(f"{line}\n" for line in header + list(uids))


def main(argv):
    if len(argv) != 3:
        sys.exit("usage: python3 -I scripts/audio_texts.py <catalogue.json> <read YYYY-MM-DD>")
    catalogue = json.loads(pathlib.Path(argv[1]).read_text(encoding="utf-8"))
    graphs = [json.loads((ROOT / name).read_text(encoding="utf-8")) for name in GRAPHS]
    uids = listed(audio_uids(catalogue), map_uids(graphs))
    (ROOT / OUT).write_text(render(catalogue["generated_at"], argv[2], uids), encoding="utf-8")
    print(f"{OUT}: {len(uids)} texts")


if __name__ == "__main__":
    main(sys.argv)
