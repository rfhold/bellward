"""Clip generation, adapted from keeper-flow/action.py for the remade body."""
from functools import lru_cache
from math import acos, atan2, cos, degrees, hypot, pi, radians, sin, sqrt, tau

import numpy as np
from scipy.interpolate import PchipInterpolator

SETTLE = (5, 0)  # Hearth Keeper chest and head pitch at rest after the fall, degrees
EXTRA_STANCE = 1.7


def rx(deg):
    c = cos(radians(deg))
    s = sin(radians(deg))
    return np.array([[1, 0, 0], [0, c, -s], [0, s, c]])


def ry(deg):
    c = cos(radians(deg))
    s = sin(radians(deg))
    return np.array([[c, 0, s], [0, 1, 0], [-s, 0, c]])


def rz(deg):
    c = cos(radians(deg))
    s = sin(radians(deg))
    return np.array([[c, -s, 0], [s, c, 0], [0, 0, 1]])


def smooth(t):
    u = max(0, min(1, t))
    return u * u * (3 - 2 * u)


@lru_cache(None)
def spline(keys):
    return PchipInterpolator(*zip(*keys))


def curve(t, *keys):
    return float(spline(keys)(np.clip(t, keys[0][0], keys[-1][0])))


def angle(v):
    return degrees(atan2(-v[2], -v[1]))


def floor(b, side, foot):
    base = b.joints["Foot" + side]
    return -np.min((b.contact[side] - base) @ rx(foot)[1])


def legs(b, side, delta, ankle_z, ankle_y):
    j = b.joints
    h, k, a = [j[q + side] for q in ("Thigh", "Shin", "Foot")]
    upper = k - h
    lower = a - k
    l1, l2 = np.linalg.norm(upper[1:]), np.linalg.norm(lower[1:])
    dz = ankle_z - h[2] - delta[2]
    dy = ankle_y - h[1] - delta[1]
    d = min(l1 + l2, max(1, hypot(dy, dz)))
    v = degrees(atan2(-dz, -dy))
    f = degrees(acos(np.clip((l1 * l1 + d * d - l2 * l2) / (2 * l1 * d), -1, 1)))
    g = degrees(acos(np.clip((l2 * l2 + d * d - l1 * l1) / (2 * l2 * d), -1, 1)))
    return v - f - angle(upper), v + g - angle(lower)


def height(b, q, delta):
    if not hasattr(b, "layers"):
        b.layers = {}
        for i, key in enumerate(b.joints):
            idx, col = np.where((b.j == i) & (b.w > 0) & b.main[:, None])
            b.layers[key] = (idx, b.v[idx] - b.joints[key], b.w[idx, col])
    h = np.zeros(len(b.v))
    pos = {}
    for key, anchor in b.joints.items():
        p = b.parent[key]
        if p is None:
            pos[key] = anchor + delta
        else:
            pos[key] = pos[p] + q[p] @ (anchor - b.joints[p])
        if key not in q:
            q[key] = q["Head"]
        idx, v, w = b.layers[key]
        h[idx] += (v @ q[key][1] + pos[key][1]) * w
    return h[b.main].min()


def pose(b, name, t):
    run = name == "Running"
    walk = name == "Walking"
    gait = run or walk
    fall = name == "Ragdoll"
    jump = name == "Jumping"
    low = name == "Crouching"
    phase = t * tau
    q = {}
    j = b.joints
    sway = shift = twist = lean = pitch = yaw = roll = bend = air = 0.0
    down = 1.3
    if name == "Standing":
        sway = 1.02 * sin(phase)
        pitch = 0.88 * sin(phase - 0.2)
        lean = 0.67 * sin(phase - 0.52)
        twist = 1.67 * sin(phase)
        yaw = 3.4 * sin(phase)
        down += 0.28 * sin(phase * 2)
    if gait:
        sway = (1.6 if run else 2.2) * sin(phase + 0.17)
        down = (
            6.9 + 4.7 * sin(2 * phase - 0.2)
            if run
            else 2.1 + 1.95 * cos(2 * phase - 0.43)
        )
        twist = (10 if run else 6.8) * cos(phase - 0.3)
        roll = (2.5 if run else 2) * sin(phase + 0.1)
        lean = (14 if run else 5) + (2.2 if run else 1.25) * sin(2 * phase - 0.6)
        pitch = 0.27 * lean
        yaw = -0.21 * twist
        shift = 2 if run else 1
    if low:
        bend = smooth(t / 0.315) * smooth((1 - t) / 0.31)
        shift = 23 * bend
        down += (34 + 0.77 * sin(2 * phase)) * bend
        lean = 35 * bend
        pitch = 7 * bend
        yaw = 6 * sin(phase) * bend
    if jump:
        bend = curve(
            t,
            (0, 0),
            (0.024, 0.013),
            (0.17, 1),
            (0.292, 0),
            (0.53, 0.24),
            (0.721, 0),
            (0.82, 1),
            (0.983, 0.012),
            (1, 0),
        )
        shift = 13 * bend
        down += 23 * bend
        lean = 30 * bend
        pitch = 5 * bend
        air = max(0, 1 - ((t - 0.51) / 0.218) ** 2)
        down -= 42 * air
        twist = 11 * air
    if fall:
        shift = curve(
            t, (0, 0), (0.1, 4), (0.32, 36), (0.45, 63), (0.57, 70), (0.78, 76)
        )
        down = curve(
            t,
            (0, 1.3),
            (0.1, 4),
            (0.24, 17),
            (0.435, 78),
            (0.506, 66),
            (0.605, 76),
            (0.72, 75),
        )
        lean = curve(
            t,
            (0, 0),
            (0.12, -27),
            (0.31, -36),
            (0.435, -53),
            (0.53, -95),
            (0.615, -81),
            (0.73, -93),
            (0.8, -91),
        )
        pitch = curve(
            t,
            (0, 0),
            (0.13, -43),
            (0.35, -17),
            (0.47, -33),
            (0.56, -104),
            (0.63, -71),
            (0.75, -99),
            (0.88, -94),
        )
        settle = smooth((t - 0.64) / 0.21)
        chest, head = SETTLE
        lean -= settle * chest
        pitch -= settle * head
        yaw = curve(t, (0, 0), (0.33, 12), (0.55, -10), (0.83, -27))
    q["Hips"] = rx(
        curve(
            t, (0, 0), (0.23, -13), (0.44, -48), (0.53, -83), (0.61, -89), (0.74, -90)
        )
        if fall
        else 0
    )
    q["Spine"] = rx(0.62 * lean) @ ry(0.5 * twist) @ rz(roll * 0.5)
    if fall:
        q["Spine"] = rx(lean * 0.65) @ rx(
            0.35 * degrees(atan2(q["Hips"][2, 1], q["Hips"][1, 1]))
        )
    q["Chest"] = rx(lean) @ ry(twist) @ rz(roll)
    q["Neck"] = rx(0.44 * lean + 0.56 * pitch) @ ry(yaw * 0.4)
    q["Head"] = rx(pitch) @ ry(yaw) @ rz(0.25 * roll)
    delta = np.array([sway, -down, -shift])
    targets = {}
    for tag, s in [(".L", 1), (".R", -1)]:
        z = j["Foot" + tag][2]
        foot = lift = 0.0
        upper = 2 + lean
        lower = upper - 5
        spread = 1
        abduction = turn = 0.0
        if name == "Standing":
            upper += s * 1.2 * sin(phase - 0.36)
            lower += s * 1.9 * sin(phase - 0.61)
        if gait:
            u = (t + (0 if s == 1 else 0.5)) % 1
            duty = 0.34 if run else 0.585
            span = 29 if run else 24.5
            z = -5 if run else -4.5
            if u <= duty:
                l = u / duty
                z += span * (1 - 2 * l)
                foot = curve(
                    l,
                    (0, -8 if run else -12),
                    (0.23, 0),
                    (0.72, 0),
                    (1, 27 if run else 17),
                )
            else:
                l = (u - duty) / (1 - duty)
                z -= span * cos(pi * l) + (9.5 if run else 3.1) * sin(2 * pi * l)
                lift = curve(
                    l,
                    (0, 0),
                    (0.26, 25 if run else 5),
                    (0.55, 18 if run else 3),
                    (0.83, 6 if run else 1.5),
                    (1, 0),
                )
                foot = curve(
                    l,
                    (0, 27 if run else 17),
                    (0.29, 57 if run else 26),
                    (0.62, 19 if run else 7),
                    (0.88, -12 if run else -15),
                    (1, -8 if run else -12),
                )
            swing = cos(u * tau - 0.24)
            upper = (15 if run else 7) + (40 if run else 19) * swing
            lower = upper - (73 - 6 * swing if run else 14 - 7 * swing)
            spread = 4 if run else 1.7
            turn = s * (11 if run else 5)
        if low:
            upper -= 57 * bend
            lower -= 108 * bend
            spread += 5 * bend
            turn = s * 14 * bend
        if jump:
            foot = air * (22 if s > 0 else 39)
            lift = air * (59 if s > 0 else 51)
            z += air * (9 if s > 0 else -28)
            upper = curve(
                t,
                (0, 2),
                (0.175, 54),
                (0.397, -100 if s > 0 else -66),
                (0.665, -42),
                (0.829, 33),
                (1, 2),
            )
            lower = upper - curve(
                t, (0, 5), (0.16, 15), (0.43, 35), (0.74, 15), (0.92, 5)
            )
            spread += air * 17 + 6 * bend
        if fall:
            u = t if s > 0 else t * 0.963
            foot = curve(
                u,
                (0, 0),
                (0.26, 0),
                (0.42, -23),
                (0.55, -79),
                (0.67, -63),
                (0.77, -83),
                (0.93, -76),
            )
            abduction = s * smooth((u - 0.23) / 0.46) * (15 if s > 0 else 8)
            upper = curve(
                u,
                (0, 2),
                (0.21, -54),
                (0.38, -119),
                (0.5, -78),
                (0.59, -71),
                (0.71, -84),
                (0.87, -83),
            )
            lower = curve(
                u,
                (0, -3),
                (0.24, -100),
                (0.39, -151),
                (0.55, -124),
                (0.66, -86),
                (0.77, -99),
                (0.91, -74),
            )
            spread = curve(
                u, (0, 1), (0.32, 52), (0.51, 37), (0.74, 49 if s > 0 else 24)
            )
        else:
            h = floor(b, tag, foot) + lift
            hip, knee, ankle = [j[a + tag] for a in ("Thigh", "Shin", "Foot")]
            limb = np.linalg.norm((knee - hip)[1:]) + np.linalg.norm((ankle - knee)[1:])
            inward = 0
            if gait:
                instep = (s * (ankle[0] - b.contact[tag][:, 0])).max()
                stance = instep + (2.65 if run else 3.6) + EXTRA_STANCE
                if run and u > duty:
                    # Let the raised knee pass outside the planted calf.
                    stance += 4.5 * sin(pi * (u - duty) / (1 - duty)) ** 2
                inward = s * max(0, abs(ankle[0]) - stance)
            offset = -sway - inward
            dx = ankle[0] - hip[0]
            cap = (
                sqrt(
                    max(
                        0,
                        (limb - (0.75 if run else 0.24)) ** 2
                        - (z - hip[2] - delta[2]) ** 2
                        + dx**2
                        - (dx + offset) ** 2,
                    )
                )
                + h
                - hip[1]
            )
            delta[1] = min(delta[1], cap)
            targets[tag] = (z, h, foot, offset, dx)
        for part, deg in [
            ("UpperArm", upper),
            ("Forearm", lower),
            ("Hand", 0.9 * lower + 0.1 * upper),
        ]:
            q[part + tag] = (
                rx(deg) @ rz(s * spread)
                if fall
                else rz(s * spread) @ ry(turn) @ rx(deg)
            )
        if fall:
            targets[tag] = (u, s, foot, abduction)
    if fall:
        for tag in targets:
            q["Skirt" + tag] = q["Hips"] @ rx(-11 * smooth((t - 0.3) / 0.146))
            q["Apron" + tag] = q["Hips"]
            for key in ["Thigh", "Shin", "Foot"]:
                q[key + tag] = q["Hips"]
        if t > 0.3:
            delta[1] -= height(b, q, delta) * smooth((t - 0.39) / 0.062)
            delta[1] += max(0, -height(b, q, delta))
    for tag, v in targets.items():
        if fall:
            u, s, foot, turn = v
            h = floor(b, tag, foot) + curve(
                u,
                (0, 0),
                (0.425, 0),
                (0.547, 29 if s > 0 else 11),
                (0.69, 0),
                (0.75, 4),
                (0.82, 0),
            )
            hip, knee, ankle = [j[a + tag] for a in ("Thigh", "Shin", "Foot")]
            limb = np.linalg.norm((knee - hip)[1:]) + np.linalg.norm((ankle - knee)[1:])
            max_z = sqrt(max(0, (limb - 0.15) ** 2 - (h - hip[1] - delta[1]) ** 2))
            reach = curve(
                u,
                (0, ankle[2]),
                (0.23, ankle[2]),
                (0.38, ankle[2] + 5),
                (0.45, -2),
                (0.6, 7),
                (0.73, 11),
            )
            knee_bend = curve(
                u,
                (0, 0),
                (0.4, 0),
                (0.55, 11 if s > 0 else 6),
                (0.69, 2),
                (0.8, 0.7 if s > 0 else 0.2),
            )
            z = delta[2] + min(max_z - knee_bend, reach - delta[2])
            thigh, shin = legs(b, tag, delta, z, h)
        else:
            z, h, foot, offset, dx = v
            a = j["Thigh" + tag][1] + delta[1]
            vertical = sqrt(max(0, (a - h) ** 2 + (dx + offset) ** 2 - dx**2))
            thigh, shin = legs(b, tag, delta, z, a - vertical)
            abduction = degrees(atan2(dx + offset, a - h) - atan2(dx, vertical))
            turn = 0
        apron = thigh if fall else min(4, thigh) * 0.91
        skirt = thigh if fall else max(thigh, -14) + min(thigh + 14, 0) * 0.52
        if fall:
            tilt = degrees(atan2(q["Hips"][2, 1], q["Hips"][1, 1]))
            apron = thigh - 5 * smooth((tilt - thigh) / 36)
            skirt = (
                0.16 * thigh
                + 0.84 * tilt
                - (11 - 9 * smooth((t - 0.57) / 0.16)) * smooth((t - 0.3) / 0.146)
            )
        for bone, deg in [
            ("Thigh", thigh),
            ("Shin", shin),
            ("Foot", foot),
            ("Apron", apron),
            ("Skirt", skirt),
        ]:
            q[bone + tag] = ry(
                turn * 0.38 if bone in ("Apron", "Skirt") else turn
            ) @ rx(deg)
            if not fall and bone in ("Thigh", "Shin"):
                q[bone + tag] = rz(abduction) @ q[bone + tag]
    if fall:
        a = [
            degrees(atan2(q[key][2, 1], q[key][1, 1])) for key in ("Apron.L", "Apron.R")
        ]
        for tag, deg in zip((".L", ".R"), a):
            q["Apron" + tag] = rx(deg * 0.45 + min(a) * 0.55)
            open_angle = (13 if tag == ".L" else -6) * smooth((t - 0.40) / 0.17)
            for key in ("Apron", "Skirt"):
                q[key + tag] = q[key + tag] @ rz(open_angle)
        delta[1] += max(0, -height(b, q, delta))
    elif gait or jump:
        # A raised knee also pulls the opposite panel toward the centre.
        angles = [
            degrees(atan2(q[a][2, 1], q[a][1, 1])) for a in ("Apron.L", "Apron.R")
        ]
        lead = min(angles)
        for tag, deg in zip((".L", ".R"), angles):
            stretch = smooth((-lead - 6) / 30)
            q["Apron" + tag] = rx(deg + (lead - deg) * 0.51 * stretch - 2.2 * stretch)
            if run:
                shin = q["Shin" + tag]
                bend = degrees(atan2(shin[2, 1], shin[1, 1]))
                q["Skirt" + tag] = rx(11.5 + 11 * smooth((bend - 10) / 60))
            if jump:
                q["Skirt" + tag] = rx(6 * air - 11 * bend)
    elif low:
        for tag in (".L", ".R"):
            q["Skirt" + tag] = rx(-15 * bend)
    frame = {}
    for key, mat in q.items():
        if key not in list(b.joints)[:21]:
            continue
        parent = b.parent[key]
        frame[key] = (
            q[parent].T @ mat if parent else mat,
            j[key] - j[parent] if parent else j[key] + delta,
        )
    return frame


def motion(b):
    result = {}
    for name, n in [
        ("Standing", 120),
        ("Walking", 32),
        ("Running", 20),
        ("Crouching", 72),
        ("Jumping", 40),
        ("Ragdoll", 54),
    ]:
        result[name] = [pose(b, name, i / n) for i in range(n + 1)]
    return result
