"""Carving: solids as distances on a grid (negative inside), cut and joined like stone. Numbers only, no Blender."""
import numpy as np

F = np.float32


class Block:
    """The grid a solid is carved in. x to the right, y to the back, z up. Arrays broadcast, so that what depends on
    two directions only costs two."""

    def __init__(self, low, high, step):
        self.low, self.step = np.array(low, F), step
        axes = [np.arange(a, b + step, step, dtype=F) for a, b in zip(low, high)]
        self.x, self.y, self.z = axes[0][:, None, None], axes[1][None, :, None], axes[2][None, None, :]
        self.shape = tuple(len(a) for a in axes)


def length(*parts):
    total = 0
    for part in parts:
        total = total + part * part
    return np.sqrt(total)


def outline(points, u, v):
    """Distance to a closed outline through `points`, in the two directions u and v."""
    p = np.array(points, F)
    q = np.roll(p, -1, axis=0)
    best = None
    inside = None
    for (ax, ay), (bx, by) in zip(p, q):
        ex, ey = bx - ax, by - ay
        wx, wy = u - ax, v - ay
        t = np.clip((wx * ex + wy * ey) / max(ex * ex + ey * ey, 1e-12), 0, 1)
        d = (wx - ex * t) ** 2 + (wy - ey * t) ** 2
        best = d if best is None else np.minimum(best, d)
        up = (v >= ay) != (v >= by)
        slope = ex / ey if ey else 0.0
        hit = up & (u < ax + (v - ay) * slope)
        inside = hit if inside is None else inside ^ hit
    return np.where(inside, -np.sqrt(best), np.sqrt(best)).astype(F)


def curve(points, per=10, closed=True):
    """A smooth line through the points (centripetal Catmull-Rom). A point written (a, b, 0) stays a corner."""
    pts = [tuple(p) for p in points]
    n = len(pts)
    out = []
    count = n if closed else n - 1
    for i in range(count):
        p0, p1, p2, p3 = pts[(i - 1) % n], pts[i], pts[(i + 1) % n], pts[(i + 2) % n]
        if not closed:
            p0 = pts[max(i - 1, 0)]
            p3 = pts[min(i + 2, n - 1)]
        sharp1, sharp2 = len(p1) == 3, len(p2) == 3
        a, b, c, d = (np.array(p[:2], float) for p in (p0, p1, p2, p3))
        if sharp1:
            a = b - (c - b)
        if sharp2:
            d = c + (c - b)
        ta = 0.0
        tb = ta + max(np.linalg.norm(b - a), 1e-6) ** 0.5
        tc = tb + max(np.linalg.norm(c - b), 1e-6) ** 0.5
        td = tc + max(np.linalg.norm(d - c), 1e-6) ** 0.5
        for k in range(per):
            t = tb + (tc - tb) * k / per
            a1 = (tb - t) / (tb - ta) * a + (t - ta) / (tb - ta) * b
            a2 = (tc - t) / (tc - tb) * b + (t - tb) / (tc - tb) * c
            a3 = (td - t) / (td - tc) * c + (t - tc) / (td - tc) * d
            b1 = (tc - t) / (tc - ta) * a1 + (t - ta) / (tc - ta) * a2
            b2 = (td - t) / (td - tb) * a2 + (t - tb) / (td - tb) * a3
            out.append(tuple((tc - t) / (tc - tb) * b1 + (t - tb) / (tc - tb) * b2))
    if not closed:
        out.append(pts[-1][:2])
    return out


def mirrored(half):
    """A front outline from its right half, listed from the bottom up."""
    return [p for p in half] + [((-p[0],) + tuple(p[1:])) for p in reversed(half)]


def width(points, v):
    """How wide something is at the height v, from a table of (height, width)."""
    table = sorted(points)
    a, b = np.array([p[0] for p in table], F), np.array([p[1] for p in table], F)
    return np.interp(v, a, b).astype(F)


# Joining and cutting. k is how far the two flow into each other.
def cross(a, b, r=0.0):
    """Both at once, with an edge rounded by r."""
    a, b = a + r, b + r
    return np.minimum(np.maximum(a, b), 0) + length(np.maximum(a, 0), np.maximum(b, 0)) - r


def join(a, b, k=0.0):
    if k <= 0:
        return np.minimum(a, b)
    h = np.maximum(k - np.abs(a - b), 0) / k
    return np.minimum(a, b) - h * h * h * k / 6


def cut(a, b, k=0.0):
    """a without b."""
    return -join(-a, b, k)


def meet(a, b, k=0.0):
    return -join(-a, -b, k)


def box(b, at, half, r=0.0, turn=None):
    x, y, z = moved(b, at, turn)
    qx, qy, qz = np.abs(x) - half[0] + r, np.abs(y) - half[1] + r, np.abs(z) - half[2] + r
    return length(np.maximum(qx, 0), np.maximum(qy, 0), np.maximum(qz, 0)) + np.minimum(np.maximum(qx, np.maximum(qy, qz)), 0) - r


def egg(b, at, half, turn=None):
    x, y, z = moved(b, at, turn)
    k0 = length(x / half[0], y / half[1], z / half[2])
    k1 = length(x / half[0] ** 2, y / half[1] ** 2, z / half[2] ** 2)
    return (k0 * (k0 - 1) / np.maximum(k1, 1e-6)).astype(F)


def rod(b, a, c, r, r2=None):
    """A rod from a to c, round at its ends, thinner or thicker at c with r2."""
    a, c = np.array(a, F), np.array(c, F)
    d = c - a
    px, py, pz = b.x - a[0], b.y - a[1], b.z - a[2]
    t = np.clip((px * d[0] + py * d[1] + pz * d[2]) / float(d @ d), 0, 1)
    size = r if r2 is None else r + (r2 - r) * t
    return length(px - d[0] * t, py - d[1] * t, pz - d[2] * t) - size


def drum(b, at, r, half, edge=0.0, turn=None, squash=1.0, r2=None):
    """A cylinder that stands up. r2 is its radius at the top."""
    x, y, z = moved(b, at, turn)
    radius = r if r2 is None else r + (r2 - r) * np.clip((z + half) / (2 * half), 0, 1)
    return cross(length(x, y / squash) - radius, np.abs(z) - half, edge)


def turned(x, y, z, turn):
    """Turned back by degrees about x, then y, then z."""
    ax, ay, az = (np.deg2rad(a) for a in turn)
    for (c, s), pair in (((np.cos(az), np.sin(az)), "xy"), ((np.cos(ay), np.sin(ay)), "zx"), ((np.cos(ax), np.sin(ax)), "yz")):
        c, s = F(c), F(s)
        if pair == "xy":
            x, y = c * x + s * y, -s * x + c * y
        elif pair == "zx":
            z, x = c * z + s * x, -s * z + c * x
        else:
            y, z = c * y + s * z, -s * y + c * z
    return x, y, z


def moved(b, at, turn=None):
    x, y, z = b.x - F(at[0]), b.y - F(at[1]), b.z - F(at[2])
    return turned(x, y, z, turn) if turn else (x, y, z)


class Turned:
    """The same block seen by something that is turned or moved in it: what is drawn in it comes out turned."""

    def __init__(self, b, at=(0, 0, 0), turn=(0, 0, 0), size=1.0, pivot=(0, 0, 0)):
        x, y, z = b.x - F(at[0] + pivot[0]), b.y - F(at[1] + pivot[1]), b.z - F(at[2] + pivot[2])
        x, y, z = turned(x, y, z, turn)
        self.x, self.y, self.z = x / F(size) + F(pivot[0]), y / F(size) + F(pivot[1]), z / F(size) + F(pivot[2])
        self.size = size


def whole(b, d):
    return np.broadcast_to(np.asarray(d, F), b.shape).copy()


def placed(b, source, d, at=(0, 0, 0), turn=(0, 0, 0), size=1.0, pivot=(0, 0, 0), far=0.3):
    """A solid carved upright in a block of its own, turned about `pivot`, made `size` as large and moved by `at`."""
    d = np.broadcast_to(np.asarray(d, F), source.shape)
    x, y, z = b.x - F(at[0] + pivot[0]), b.y - F(at[1] + pivot[1]), b.z - F(at[2] + pivot[2])
    x, y, z = turned(x, y, z, turn)
    place = []
    inside = True
    for axis, (part, n) in enumerate(zip((x, y, z), source.shape)):
        g = (part / F(size) + F(pivot[axis]) - source.low[axis]) / F(source.step)
        inside = inside & (g >= 0) & (g <= n - 1.001)
        g = np.clip(g, 0, n - 1.001)
        i = g.astype(np.int32)
        place.append((i, (g - i).astype(F)))
    (i, u), (j, v), (k, w) = (tuple(np.broadcast_to(a, b.shape) for a in pair) for pair in place)
    inside = np.broadcast_to(inside, b.shape)
    flat = d.reshape(-1)
    ny, nz = d.shape[1], d.shape[2]
    at0 = (i.astype(np.int64) * ny + j) * nz + k
    total = np.zeros(b.shape, F)
    for di in (0, 1):
        for dj in (0, 1):
            for dk in (0, 1):
                weight = (u if di else 1 - u) * (v if dj else 1 - v) * (w if dk else 1 - w)
                total += weight * flat[at0 + di * ny * nz + dj * nz + dk]
    return np.where(inside, total * F(size), F(far))
