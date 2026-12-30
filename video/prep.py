"""Packs the simulator's results into small files the renderer loads.

Needs numpy, and airflow/results/*.bin from airflow/run.sh. Run: python prep.py
"""
import json, pathlib
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
AIR = HERE.parent / "airflow"
GEAR = [[0, 110, 40], [44.45, 80, 105]]  # patch panel and switch: height, half width, depth in mm


def air(f):
    b = f.read_bytes()
    h = np.frombuffer(b[:32], "<f4")
    nx, ny, nz = map(int, h[:3])
    n = nx * ny * nz
    a = np.frombuffer(b[32:32 + 24 * n], "<f4").reshape(6, n)
    kind = np.frombuffer(b[32 + 24 * n:], "u1")
    assert len(kind) == n, f"{f.name} is cut short"
    a[[0, 1, 2, 4, 5]].T.astype("<f4").tofile(HERE / f"{f.stem}.f.bin")
    kind.tofile(HERE / f"{f.stem}.t.bin")
    j = json.loads(f.with_suffix(".json").read_text())
    return dict(rh=400 if f.stem.startswith("g9") else 267, wall=100, gear=GEAR, n=[nx, ny, nz], dx=float(h[3]),
                y0=float(h[4]), z0=float(h[5]), base=float(h[6]), zm=float(h[7]), Tin=j["Tin"])


b = (AIR / "mount-in-rack.stl").read_bytes()
tri = np.frombuffer(b, np.dtype([("n", "<f4", 3), ("v", "<f4", 9), ("a", "<u2")]), int.from_bytes(b[80:84], "little"), 84)
tri["v"].tofile(HERE / "mount.bin")
cases = {f.stem: air(f) for f in sorted((AIR / "results").glob("g*.bin"))}
(HERE / "data.json").write_text(json.dumps({"air": cases}, indent=1))
print(len(cases), "cases packed")
