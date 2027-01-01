"""Makes every picture the programs carry from the statues in art/statues:

    pnpm icons                the shared package and all programs that are on this computer
    pnpm icons deck cast      only these
    pnpm icons ui             only the pictures of @noah/ui

Needs Python with Pillow. The statues themselves are made by make.py, in Blender: see README.md."""
import io
import json
import os
import struct
import sys

from PIL import Image, ImageFilter

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
SIZES = json.load(open(os.path.join(HERE, "statues", "sizes.json")))

# Which statue stands for what. The second one is for 32 pixels and less.
LOGOS = {
    "noah": ("noah", "noah-near"), "chat": ("chat", "chat-near"), "deck": ("deck", "deck"), "workspace": ("workspace", "workspace"),
    "keeptang": ("keeptang", "keeptang"), "calendar": ("calendar", "calendar"), "cast": ("cast", "cast"), "killterminal": ("killterminal", "killterminal"),
    "battery": ("battery-live-0.62", "battery-live-0.62"), "microphone": ("microphone-live", "microphone-live-near"),
    "live": ("microphone-live", "microphone-live-near"), "cut": ("microphone-cut", "microphone-cut"), "none": ("microphone-none", "microphone-none-near"),
}
_open = {}


def statue(name):
    if name not in _open:
        _open[name] = Image.open(os.path.join(HERE, "statues", name + ".webp")).convert("RGBA")
    return _open[name]


def crisp(picture, size):
    """What is small loses its edges, and gets them back."""
    if size > 64:
        return picture
    alpha = picture.getchannel("A")
    sharp = picture.filter(ImageFilter.UnsharpMask(0.6, 110 if size <= 24 else 80, 0))
    sharp.putalpha(alpha)
    return sharp


def square(name, size, fill=None, ground=None):
    """A logo in a square: nothing behind it, unless `ground` says so. `fill` is how much of the side it takes."""
    picture = statue(LOGOS[name][1 if size <= 32 else 0])
    room = size * (fill or (1.0 if size <= 32 else 0.96))
    k = room / max(picture.size)
    w, h = max(1, round(picture.width * k)), max(1, round(picture.height * k))
    small = crisp(picture.resize((w, h), Image.LANCZOS, reducing_gap=None), size)
    out = Image.new("RGBA", (size, size), ground or (0, 0, 0, 0))
    out.alpha_composite(small, ((size - w) // 2, (size - h) // 2))
    return out


def in_circle(name, size, share, ground=None):
    """A logo whose every point lies in a circle of `share` of the side: for systems that cut a circle out of it."""
    picture = statue(LOGOS[name][0])
    w, h = picture.size
    far = 0
    rows = picture.getchannel("A").point(lambda a: 255 if a > 8 else 0)
    for y in range(0, h, 2):
        box = rows.crop((0, y, w, y + 1)).getbbox()
        if box:
            far = max(far, *(((x - w / 2) ** 2 + (y - h / 2) ** 2) ** 0.5 for x in (box[0], box[2])))
    k = size * share / 2 / far
    small = picture.resize((round(w * k), round(h * k)), Image.LANCZOS)
    out = Image.new("RGBA", (size, size), ground or (0, 0, 0, 0))
    out.alpha_composite(small, ((size - small.width) // 2, (size - small.height) // 2))
    return out


def on_plate(name, size, ground="#000000", share=0.86):
    """For iOS and for web apps that are cut by the system: opaque to its edges."""
    picture = square(name, size, fill=share * 0.8, ground=ground)
    return picture.convert("RGB")


def white(picture):
    """Only the shape, which Android colours itself. The light of the stone stays as what lets the ground through."""
    grey = picture.convert("L")
    alpha = picture.getchannel("A")
    shade = grey.point(lambda v: min(255, 70 + round(v * 0.9)))
    both = Image.new("L", picture.size)
    both.putdata([a * s // 255 for a, s in zip(alpha.getdata(), shade.getdata())])
    out = Image.new("RGBA", picture.size, (255, 255, 255, 0))
    out.putalpha(both)
    return out


def png(picture):
    data = io.BytesIO()
    picture.save(data, "PNG", optimize=True)
    return data.getvalue()


def bitmap(picture):
    """One picture of an .ico as a bitmap: what every reader of icons knows, unlike a PNG below 256 pixels."""
    size = picture.width
    flipped = picture.transpose(Image.FLIP_TOP_BOTTOM)
    r, g, b, a = flipped.split()
    pixels = Image.merge("RGBA", (b, g, r, a)).tobytes()
    mask = bytes(-(-size // 32) * 4 * size)
    return struct.pack("<IiiHHIIiiII", 40, size, size * 2, 1, 32, 0, 0, 0, 0, 0, 0) + pixels + mask


def ico(name):
    pictures = [(size, png(square(name, size)) if size == 256 else bitmap(square(name, size))) for size in (16, 20, 24, 32, 40, 48, 64, 256)]
    head, at, body = struct.pack("<HHH", 0, 1, len(pictures)), 6 + 16 * len(pictures), b""
    for size, data in pictures:
        head += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32, len(data), at)
        at += len(data)
        body += data
    return head + body


def logo(name, size):
    return lambda: png(square(name, size))


def tauri(name, folder="src-tauri/icons/"):
    """What a Tauri program needs."""
    return {folder + "32x32.png": logo(name, 32), folder + "128x128.png": logo(name, 128), folder + "128x128@2x.png": logo(name, 256), folder + "icon.ico": lambda: ico(name)}


# What a program calls a statue, whose it is, and how high in the picture it is full.
STATUES = {
    "noah": ("noah", "noah"), "chat": ("chat", "chat"), "deck": ("deck", "deck"), "workspace": ("workspace", "workspace"), "keeptang": ("keeptang", "keeptang"),
    "calendar": ("calendar", "calendar"), "cast": ("cast", "cast"), "killterminal": ("killterminal", "killterminal"), "multidesk": ("multidesk", "multidesk"),
    "microphone": ("microphone-live", "microphone"), "microphoneCut": ("microphone-cut", "microphone"), "microphoneNone": ("microphone-none", "microphone"),
    "battery": ("battery-live-0.62", "battery"), "batteryFull": ("battery-live-1", "battery"), "batteryLow": ("battery-low-1", "battery"), "batteryEmpty": ("battery-live-0", "battery"),
}


def module(name):
    file, of = STATUES[name]
    size = SIZES[file]
    # The charge of a battery rises from the ground to the crown, which is below the metal on top.
    brim = f", brim: {round(2.11 / size['high'], 3)}" if of == "battery" else ""
    return (f'import large from "../../art/{file}.webp";\nimport small from "../../art/small/{file}.webp";\nimport type {{ Statue }} from "./statue";\n\n'
            f'export const {name}: Statue = {{ of: "{of}", large, small, wide: {size["wide"]}, high: {size["high"]}{brim} }};\n').encode()


def ui():
    """The pictures of @noah/ui: each statue at 512 pixels, and at 128 for where it is small. Every one is a module of
    its own, so that a program carries only those it shows."""
    def webp(name, longest, quality):
        def make():
            picture = statue(name)
            k = longest / max(picture.size)
            small = picture.resize((round(picture.width * k), round(picture.height * k)), Image.LANCZOS)
            data = io.BytesIO()
            crisp(small, 64 if longest < 200 else 512).save(data, "WEBP", quality=quality, alpha_quality=90, method=6)
            return data.getvalue()
        return make
    files = {}
    for name in sorted(os.listdir(os.path.join(HERE, "statues"))):
        name, end = os.path.splitext(name)
        if end != ".webp":
            continue
        if not name.endswith("-near"):
            files[f"art/{name}.webp"] = webp(name, 512, 88)
        if name + "-near" not in SIZES:
            files[f"art/small/{name.removesuffix('-near')}.webp"] = webp(name, 128, 90)
    files |= {f"src/statues/{name}.ts": (lambda name=name: module(name)) for name in STATUES}
    lines = [f'export {{ {name} }} from "./{name}";' for name in STATUES]
    files["src/statues/index.ts"] = lambda: ("/** All of them, for NOAH itself. Another program takes its own from `@noah/ui/statues/<name>`. */\n" + "\n".join(lines) + "\n").encode()
    return files


def size_of(path):
    """As large as the one that is there."""
    with Image.open(path) as there:
        return there.width


def keeptang():
    """KeepTang is also a phone app: Flutter keeps a file for every system and size."""
    folder = os.path.join(ROOT, "Extensions/KeepTang")
    files = {"assets/Logo.png": logo("keeptang", 512), "assets/LogoStone.png": logo("keeptang", 512), "windows/runner/resources/app_icon.ico": lambda: ico("keeptang"), "web/favicon.png": logo("keeptang", 32)}
    files |= {"desktop/" + file: make for file, make in tauri("keeptang").items()}
    # The launcher shows the middle two thirds of its picture, Android 12 a circle of two thirds of the first one.
    kinds = [
        ("ic_launcher_monochrome.png", lambda s: white(in_circle("keeptang", s, 0.94))),
        ("ic_launcher_foreground.png", lambda s: in_circle("keeptang", s, 0.62)),
        ("android12splash.png", lambda s: in_circle("keeptang", s, 0.60)),
        ("Icon-maskable-", lambda s: on_plate("keeptang", s)),
        ("AppIcon.appiconset/Icon-App-", lambda s: on_plate("keeptang", s)),
        ("splash.png", lambda s: square("keeptang", s)), ("keeptang_receipt.png", lambda s: square("keeptang", s, 0.94)), ("LaunchImage", lambda s: square("keeptang", s)),
        ("/light-", lambda s: square("keeptang", s)), ("/dark-", lambda s: square("keeptang", s)), ("app_icon_", lambda s: square("keeptang", s)), ("/Icon-", lambda s: square("keeptang", s)),
    ]
    for part in ("android/app/src/main/res", "ios/Runner/Assets.xcassets", "macos/Runner/Assets.xcassets", "web/icons", "web/splash"):
        for at, _, names in os.walk(os.path.join(folder, part)):
            for name in names:
                file = os.path.relpath(os.path.join(at, name), folder).replace("\\", "/")
                make = next((make for sign, make in kinds if sign in file and file.endswith(".png")), None)
                if make:
                    files[file] = lambda make=make, path=os.path.join(at, name): png(make(size_of(path)))
    return files


PROGRAMS = {
    "ui": ("packages/ui", ui),
    "noah": (".", lambda: tauri("noah") | {"src-tauri/icons/tray.png": logo("noah", 32)}),
    "keeptang": ("Extensions/KeepTang", keeptang),
    "chat": ("Extensions/chat", lambda: tauri("chat")),
    "deck": ("Extensions/deck", lambda: tauri("deck") | {
        "web/public/icon.png": logo("deck", 512),
        "android/res/drawable-nodpi/moai.png": logo("deck", 384),
        "android/res/drawable-nodpi/front.png": lambda: png(in_circle("deck", 432, 0.62)),
        "android/res/mipmap-xxhdpi/icon.png": logo("deck", 144),
    }),
    "workspace": ("Extensions/workspace", lambda: tauri("workspace")),
    "microphone": ("Toolkits/Microphone", lambda: tauri("microphone") | {
        "src-tauri/icons/tray-on.png": logo("live", 32), "src-tauri/icons/tray-off.png": logo("cut", 32), "src-tauri/icons/tray-none.png": logo("none", 32),
    }),
    "battery": ("Toolkits/Battery", lambda: tauri("battery")),
    "calendar": ("Toolkits/Calendar", lambda: tauri("calendar")),
    "killterminal": ("Toolkits/KillTerminal", lambda: tauri("killterminal")),
    "cast": ("Toolkits/CastNoah", lambda: {
        "crates/host/assets/icon.ico": lambda: ico("cast"), "crates/host/assets/icon.png": logo("cast", 128), "crates/host/assets/moai.png": logo("cast", 512),
        "crates/android/res/drawable-nodpi/moai.png": logo("cast", 512), "crates/android/res/drawable-nodpi/front.png": lambda: png(in_circle("cast", 432, 0.62)),
    }),
}


def main(asked):
    unknown = [name for name in asked if name not in PROGRAMS]
    if unknown:
        sys.exit(f"No such program: {', '.join(unknown)}. There are {', '.join(PROGRAMS)}.")
    for name, (folder, files) in PROGRAMS.items():
        if asked and name not in asked:
            continue
        folder = os.path.join(ROOT, folder)
        if name != "ui" and not os.path.isdir(folder):
            print(f"{name}: not on this computer, skipped")
            continue
        made = {file: make() for file, make in files().items()}
        for file, data in made.items():
            path = os.path.join(folder, file)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "wb") as out:
                out.write(data)
        print(f"{name}: {len(made)} files, {sum(map(len, made.values())) // 1024} kB")


if __name__ == "__main__":
    main(sys.argv[1:])
