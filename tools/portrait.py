"""Proportioned head studies, adapted from the CC0 MakeHuman basemesh."""
from functools import cache
import gzip
import json
from pathlib import Path

from mathutils import Vector


@cache
def _read():
    with gzip.open(Path(__file__).with_name("heads.json.gz")) as data:
        return json.load(data)


def head_mesh(name):
    """Blender space; 0.30 m high, eye plane at z=.15, facing -Y."""
    data = _read()
    eye, points = data[name]
    return list(map(Vector, points)), data["quads"], Vector(eye)
