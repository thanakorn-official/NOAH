"""blender -b --factory-startup -P make.py -- <out folder> <names…>: the pictures themselves, 1024 pixels on the longer side.

A name may carry what its function is given: microphone:cut, battery:live:1, noah:near. Beside every picture lies its size
in the statues' own measure, where a head is 2 high, so that statues can stand side by side at one scale."""
import json, os, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import stage, statues

stage.quiet()
out, *names = stage.arguments()
step = float(os.environ.get("STEP", "0.0095"))
longer = int(os.environ.get("PIXELS", "1024"))
statues.set_step(step)
for name in names:
    t = time.time()
    what, *given = name.split(":")
    given = [True if g == "near" else float(g) if g.replace(".", "").isdigit() else g for g in given]
    statues.fresh()
    statues.ALL[what](*given)
    centre, wide, tall = statues.frame(30)
    statues.lights()
    # A hair of room, so that the soft edge of the outline is not cut off.
    room = 1.012
    px = longer / (max(wide, tall) * room)
    w, h = round(wide * room * px), round(tall * room * px)
    # An orthographic camera's size is that of the longer side.
    stage.camera(centre, turn=30, lift=0, far=11, size=max(w, h) / px)
    file = f"{out}/{name.replace(':', '-')}"
    stage.shoot(file + ".png", w, h, 128)
    with open(file + ".json", "w") as f:
        json.dump({"wide": round(w / px, 3), "high": round(h / px, 3)}, f)
    print("made", name, w, "x", h, round(time.time() - t, 1), "s", flush=True)
