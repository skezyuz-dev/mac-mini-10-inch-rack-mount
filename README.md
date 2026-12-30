# Mac mini 10-inch rack mount

A plain-front, 2U mount for an M5 Pro Mac mini in a 10-inch rack, built around airflow. It comes with the airflow simulator used to decide where the Mac should sit in the rack.

![The mount from four sides](images/mount.png)

> **Not printed or measured yet.** Everything here is a computer estimate. The vent, foot and power button sizes were scaled from pictures of the 2024 Mac mini, so measure your own Mac before you print.

## Print it

Files: [3MF](mount/mac-mini-rack-mount.3mf) (settings included) or [STL](mount/mac-mini-rack-mount.stl).

| | |
|---|---|
| Material | PETG, about 410 g |
| Settings | 6 walls, 100% infill, 0.2 mm layers |
| Supports | None. Print it with the front face down |
| Size | 250 × 88.1 × 148.5 mm, checked against a Bambu Lab P1S bed |

- Put the Mac into the mount before the mount goes in the rack. The front edge goes under the two tabs, then the back drops down.
- Keep the space under the Mac empty. It breathes in and out through its base.

The editable source is in [`mount/source`](mount/source), in the text format that Claude's 3D Builds uses.

### Estimated strength

Safety factor means how many times the load the part should take. All tests assume the plastic is at 45 °C (113 °F).

| Test | Safety factor | Target |
|---|---|---|
| Holding the Mac for 10 years | 4.0 | 4 |
| Leaning on the back | 5.1 | 2 |
| Pulling a cable out | 3.7 | 2 |
| Both rear arms broken | 3.7 | 2 |
| One screw lost | 5.1 | 1.5 |
| Knock on the front, aged plastic | 1.6 | 1.5 |
| Old and brittle plastic | 1.6 | 1.5 |

The 10-year and brittle tests pass with almost no margin.

## Where should the Mac go?

**At the top, with an empty unit under it.** This is the 6U layout, from the top: Mac mini (2U), empty, Dell OptiPlex Micro, switch, patch panel.

![Airflow with the Dell on top against the Mac on top](images/airflow-6u.png)

Air temperature going into the Mac while it works hard, in a 66 °F room, in a closet with the door open:

| Layout | Dell idle | Dell busy | Dell busy, steeper Mac exhaust |
|---|---|---|---|
| **6U, Mac on top** | 76 °F | 78 °F | 81 °F |
| 6U, Dell on top | 79 °F | 83 °F | 89 °F |
| **9U, Mac on top** | 76 °F | 72 °F | 74 °F |
| 9U, Dell on top | 74 °F | 79 °F | 80 °F |

The [one-minute video](../../releases/latest) shows the air moving in each layout.

### What the simulator guesses

- The Mac's fan moves 3 L/s, it uses 65 W, and its exhaust leaves the base at an angle. None of these are published, and the angle changes the result the most.
- 10% of the Mac's heat leaves through its case.
- The closet is 2 °F warmer than the room. That is a hand estimate.
- The closet wall is 100 mm (4 inches) behind the rack.
- Repeating a run can move these numbers by about 1 °F.
- The rack has a solid lid 10 mm above the Mac. The model traps far too much heat in that gap, because it doesn't let the metal carry heat away, so ignore the `tmax` values in the results. With no case heat at all, the Mac on top still came out at 78 °F (6U) and 72 °F (9U) with both busy.

### Test it for real

Put one thermometer probe just under the front of the Mac and one in the closet, away from the rack. Run the Mac hard until both settle. In the 6U layout the air under the Mac should be about 8–14 °F warmer than the closet.

## Run the simulator

It is a 3D lattice-Boltzmann air model with heat, in one Rust file with no dependencies. You need Rust, Bash and Python.

```bash
bash airflow/run.sh g6_mactop    # one layout, 5 to 10 minutes
bash airflow/run.sh              # all 13
python airflow/summary.py
```

The saved results are in [`airflow/results`](airflow/results). To render the video (Windows with Git Bash, Node, numpy, and Edge or Chrome), run all 13 layouts, then:

```bash
python video/prep.py
bash video/render.sh
```

---

Made with Claude Opus 5.6. [MIT license](LICENSE).
