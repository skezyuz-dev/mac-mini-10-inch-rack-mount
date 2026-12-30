"""Prints the air temperature going into the Mac in every saved result. Run: python summary.py"""
import json, pathlib

CLOSET_F = 68  # 66 F room plus 2 F for a closet with its door open, which is a hand estimate

for f in sorted((pathlib.Path(__file__).parent / "results").glob("*.json")):
    j = json.loads(f.read_text())
    print(f"{f.stem:21s} +{j['Tin']:4.1f} C  = {CLOSET_F + 1.8 * j['Tin']:.0f} F   heat leaving {j['heat_out_W']:.0f} of {j['heat_in_W']:.0f} W")
