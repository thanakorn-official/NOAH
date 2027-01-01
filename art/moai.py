"""The moai. Its head is 2 high: the chin stands at 0, the crown is at 2. It looks along -y."""
import numpy as np
from carve import F, box, cross, curve, cut, drum, join, length, mirrored, outline, width

# From the side: crown, forehead, brow, cheek, the ground of the lips, chin, the cut under the jaw, and the flat back.
SIDE = [
    (0.34, 1.76), (0.24, 1.90), (0.02, 1.965), (-0.20, 1.94), (-0.335, 1.855), (-0.43, 1.70), (-0.505, 1.585),
    (-0.575, 1.515, 0), (-0.545, 1.425, 0), (-0.375, 1.395, 0),
    (-0.345, 1.26), (-0.365, 1.02), (-0.40, 0.80), (-0.425, 0.62), (-0.45, 0.45), (-0.485, 0.28), (-0.515, 0.14),
    (-0.485, 0.0, 0), (-0.16, 0.045, 0), (0.12, 0.20, 0), (0.345, 0.24, 0), (0.385, 0.75), (0.39, 1.35),
]
# From the front, the right half from the chin up.
FRONT = [(0.0, -0.012), (0.24, -0.002), (0.335, 0.045), (0.425, 0.21), (0.472, 0.50), (0.482, 0.85), (0.468, 1.20), (0.455, 1.50), (0.425, 1.72), (0.355, 1.88), (0.22, 1.965), (0.0, 1.995)]
# From above: the face is narrower than the back of the head.
PLAN = [(0.0, -0.66), (0.30, -0.635), (0.375, -0.56), (0.455, -0.30), (0.488, 0.0), (0.465, 0.24), (0.39, 0.38), (0.0, 0.42)]
NOSE = [(-0.34, 1.47, 0), (-0.545, 1.47), (-0.556, 1.38), (-0.585, 1.22), (-0.645, 1.03), (-0.725, 0.865), (-0.775, 0.765), (-0.768, 0.705), (-0.70, 0.668, 0), (-0.50, 0.655), (-0.28, 0.67, 0)]


def ball(x, y, z, half):
    """An egg, in coordinates that may already be folded at the middle of the face."""
    k0 = length(x / half[0], y / half[1], z / half[2])
    k1 = length(x / half[0] ** 2, y / half[1] ** 2, z / half[2] ** 2)
    return k0 * (k0 - 1) / np.maximum(k1, 1e-6)


def features(b, stone, mouth=0.0, wide=1.0, nose_out=1.0, chin=True):
    """Cuts the sockets and adds nose, lips and chin to a block whose face stands where the head's does.
    `mouth` lifts its corners. `wide` spreads the face."""
    x, y, z = b.x / F(wide), b.y, b.z
    ax = np.abs(x)
    # The sockets, deep under the brow beside the nose, shallow towards the ear.
    socket = ball(ax - 0.245, y + 0.47, z - 1.285 + 0.12 * (ax - 0.245), (0.20, 0.20, 0.135))
    stone = cut(stone, socket, 0.03)

    # The nose: a wedge that widens downwards, its ridge narrower than its foot.
    half = width([(0.64, 0.150), (0.72, 0.160), (0.82, 0.142), (1.0, 0.110), (1.2, 0.082), (1.36, 0.072), (1.48, 0.09)], z)
    fore = np.clip((-y - 0.42) / 0.34, 0, 1)
    wedge = (ax - half * (1 - 0.46 * fore)) * 0.93
    nose = cross(outline(curve(NOSE, 8), y * F(nose_out), z), wedge, 0.022)
    wing = ball(ax - 0.142, y + 0.505, z - 0.735, (0.088, 0.15, 0.085))
    nose = join(nose, wing, 0.055)
    # The curl above the wing, and the hole below it.
    curl = length(np.maximum(np.abs(y + 0.50) - 0.085, 0), ax - 0.222, (z - 0.805) * 0.8) - 0.012
    hole = ball(ax - 0.085, y + 0.58, z - 0.655, (0.045, 0.085, 0.045))
    stone = join(stone, cut(nose, hole, 0.02), 0.022)
    stone = cut(stone, curl, 0.02)

    # The lips, pushed out, with a sharp line between them.
    zz = z + 0.62 * ax * ax * (1 if mouth <= 0 else 1 - 2.2 * mouth)
    taper = np.clip(1 - (ax / 0.285) ** 2, 0, 1) ** 0.5
    upper = length((y + 0.43) / 1.45, zz - 0.545) - 0.082 * taper
    lower = length((y + 0.425) / 1.45, zz - 0.418) - 0.074 * taper
    upper = np.maximum(upper, ax - 0.29)
    lower = np.maximum(lower, ax - 0.262)
    muzzle = ball(x, y + 0.36, z - 0.49, (0.34, 0.145, 0.25))
    stone = join(stone, muzzle, 0.09)
    stone = join(stone, upper, 0.02)
    stone = join(stone, lower, 0.03)
    gap = length((y + 0.57) / 3.4, zz - 0.482) - 0.019 * np.clip(1 - (ax / 0.30) ** 2, 0, 1) ** 0.5
    stone = cut(stone, np.maximum(gap, ax - 0.30), 0.012)

    if not chin:
        return stone
    # The chin, pushed forward under a hollow.
    return join(stone, ball(x, y + 0.36, z - 0.145, (0.33, 0.215, 0.20)), 0.11)


def ears(b, stone, out=0.0):
    x, y, z = b.x, b.y, b.z
    ex = np.abs(x) - 0.478 - F(out)
    ey, ez = y - 0.055 + 0.10 * (z - 1.0), z - 0.93
    q = (np.abs(ex) - 0.036, np.abs(ey) - 0.098, np.abs(ez) - 0.475)
    ear = length(*(np.maximum(p + 0.03, 0) for p in q)) + np.minimum(np.maximum(q[0], np.maximum(q[1], q[2])) + 0.03, 0) - 0.03
    # Hollow inside, and a lobe drawn long.
    hollow = length(np.maximum(np.abs(ez - 0.10) - 0.235, 0), ey + 0.005, (ex - 0.058) * 0.8) - 0.044
    lobe = length(np.maximum(np.abs(ez + 0.325) - 0.055, 0), ey, (ex - 0.055) * 0.8) - 0.032
    ear = cut(cut(ear, hollow, 0.02), lobe, 0.015)
    return join(stone, ear, 0.02)


def head(b, mouth=0.0):
    """The head, whole."""
    side = outline(curve(SIDE, 8), b.y, b.z)
    front = outline(mirrored(curve(FRONT, 8, closed=False)), b.x, b.z)
    plan = outline(mirrored(curve(PLAN, 8, closed=False)), b.x, b.y)
    stone = cross(cross(side, front, 0.04), plan, 0.035)
    return ears(b, features(b, stone, mouth))


def bust(b, low=-0.72):
    """A short neck and heavy shoulders, cut flat where they stand."""
    x, y, z = b.x, b.y, b.z
    ax = np.abs(x)
    neck = cross(cross(ax - width([(-0.45, 0.50), (-0.15, 0.40), (0.1, 0.36), (0.5, 0.36)], z), np.abs(y - 0.06) - 0.285, 0.10), np.abs(z - 0.0) - 0.5, 0.02)
    front = outline(mirrored(curve([(0.0, low - 0.1), (0.90, low - 0.1, 0), (0.905, -0.58), (0.86, -0.33), (0.72, -0.145), (0.47, -0.045), (0.0, 0.0)], 8, closed=False)), x, z)
    side = outline(curve([(0.43, low - 0.1, 0), (-0.50, low - 0.1, 0), (-0.515, -0.58), (-0.45, -0.34), (-0.27, -0.12), (-0.02, -0.02), (0.26, -0.03), (0.41, -0.22), (0.45, -0.5)], 8), y, z)
    plan = outline(mirrored(curve([(0.0, -0.53), (0.47, -0.50), (0.78, -0.32), (0.925, 0.0), (0.86, 0.28), (0.5, 0.43), (0.0, 0.46)], 8, closed=False)), x, y)
    body = cross(cross(front, side, 0.06), plan, 0.06)
    # The arms lie close to the chest: only a line tells them apart.
    line = length(ax - 0.60 - 0.13 * (z + 0.6), (y + 0.46) * 0.5) - 0.026
    body = cut(body, np.maximum(line, z + 0.30), 0.035)
    return np.maximum(join(neck, body, 0.08), low - z)


def topknot(b, at=(0.0, 0.02, 1.93), r=0.40, h=0.17):
    """The pukao, of red stone, with the knob on it."""
    low = drum(b, (at[0], at[1], at[2] + h), r, h, 0.045, squash=0.92, r2=r * 0.97)
    knob = drum(b, (at[0], at[1], at[2] + 2 * h + 0.06), r * 0.5, 0.075, 0.035, squash=0.92)
    return join(low, knob, 0.02)
