"""异色恶魔叮（洛克王国：世界）CC 皮肤精灵图集与托盘图标生成器。

运行：python generate.py
输出：sprite.png、sprite.json、../..//assets/shiny-emoding-icon.png

绘制风格参考《洛克王国：世界》S2 异色恶魔叮：
粉白渐变圆滚身体、粉色兜帽与猫耳（蓝紫内耳）、粉色蝙蝠翼、
蓝紫箭头尾巴、半眯坏笑眼与蓝色泪光。
"""

import json
import math
import os
from PIL import Image, ImageDraw, ImageFilter, ImageFont

S = 4  # 超采样倍率
FRAME = 128
PX = FRAME * S
COLS = 8
ROWS = 23

OUTLINE = (84, 58, 72, 255)
CREAM = (255, 251, 245, 255)
CREAM_SHADE = (226, 220, 231, 255)
PINK_PALE = (252, 210, 222, 255)
PINK = (242, 154, 182, 255)
PINK_DEEP = (219, 107, 148, 255)
BLUE_PALE = (198, 213, 252, 255)
BLUE = (150, 167, 236, 255)
BLUE_DEEP = (112, 128, 208, 255)
MOUTH = (122, 54, 74, 255)
TONGUE = (238, 130, 150, 255)
SPARKLE = (255, 236, 158, 255)
WHITE = (255, 255, 255, 255)

ROOT = os.path.dirname(os.path.abspath(__file__))
ICON_PATH = os.path.normpath(os.path.join(ROOT, "..", "..", "assets", "shiny-emoding-icon.png"))


def cubic(p0, p1, p2, p3, n=24):
    out = []
    for i in range(n + 1):
        t = i / n
        u = 1 - t
        x = u**3 * p0[0] + 3 * u * u * t * p1[0] + 3 * u * t * t * p2[0] + t**3 * p3[0]
        y = u**3 * p0[1] + 3 * u * u * t * p1[1] + 3 * u * t * t * p2[1] + t**3 * p3[1]
        out.append((x, y))
    return out


def arc_points(cx, cy, rx, ry, a0, a1, n=28):
    return [
        (cx + rx * math.cos(a0 + (a1 - a0) * i / n), cy + ry * math.sin(a0 + (a1 - a0) * i / n))
        for i in range(n + 1)
    ]


def sc(pts):
    return [(x * S, y * S) for x, y in pts]


def shape(draw, pts, fill, outline=OUTLINE, width=1.8, closed=True):
    p = sc(pts)
    if fill is not None:
        draw.polygon(p, fill=fill)
    if outline is not None:
        line = p + ([p[0]] if closed else [])
        draw.line(line, fill=outline, width=max(1, round(width * S)), joint="curve")


def ellipse(draw, cx, cy, rx, ry, fill, outline=OUTLINE, width=1.8):
    box = [(cx - rx) * S, (cy - ry) * S, (cx + rx) * S, (cy + ry) * S]
    draw.ellipse(box, fill=fill, outline=outline, width=max(1, round(width * S)))


def line(draw, pts, color, width=1.8):
    draw.line(sc(pts), fill=color, width=max(1, round(width * S)), joint="curve")


def mix(a, b, t):
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (255,)


def star(draw, cx, cy, r1, r2, color, n=4):
    pts = []
    for i in range(n * 2):
        a = -math.pi / 2 + i * math.pi / n
        r = r1 if i % 2 == 0 else r2
        pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    shape(draw, pts, color, None)


def heart(draw, cx, cy, size, color):
    pts = []
    for i in range(33):
        t = 2 * math.pi * i / 32
        x = 16 * math.sin(t) ** 3
        y = -(13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t))
        pts.append((cx + x * size / 18, cy + y * size / 18))
    shape(draw, pts, color, OUTLINE, 1.0)


def ear(draw, cx, cy, tilt, rx=9.5, h=18):
    """猫耳：粉色外廓 + 蓝紫内耳"""
    left = (cx - rx, cy)
    tip = (cx + tilt, cy - h)
    right = (cx + rx, cy)
    outline_pts = cubic(left, (cx - rx * 0.8, cy - h * 0.65), (tip[0] - 2, tip[1] - 1), tip, 12)[:-1]
    outline_pts += cubic(tip, (tip[0] + 2, tip[1] - 1), (cx + rx * 0.8, cy - h * 0.65), right, 12)
    outline_pts += [left]
    shape(draw, outline_pts, PINK, OUTLINE, 1.8)
    inner = [
        (cx - rx * 0.52, cy - 2.5),
        (tip[0], tip[1] + 4.5),
        (cx + rx * 0.52, cy - 2.5),
    ]
    shape(draw, inner, BLUE, None)


def bat_wing(draw, sx, sy, side, flap=0.0, front=False, tiny=False):
    """蝙蝠翼：小巧圆润的粉色翼膜 + 蓝紫翼尖 + 扇形缺刻"""
    d = 1 if side > 0 else -1
    lift = 8 * flap
    span = 21 if not tiny else 17
    tip = (sx + d * span, sy - 16 - lift)
    mid1 = (sx + d * span * 0.74, sy - 1 - lift * 0.6)
    mid2 = (sx + d * span * 0.46, sy + 5 - lift * 0.3)
    base = (sx + d * 3, sy + 6)
    pts = [base]
    pts += cubic(base, (sx + d * span * 0.55, sy - 10 - lift), (sx + d * span * 0.92, sy - 21 - lift), tip, 14)
    pts += cubic(tip, (sx + d * (span + 2), sy - 6 - lift * 0.6), (sx + d * (span + 1), sy + 3), mid1, 10)
    pts += cubic(mid1, (sx + d * span * 0.60, sy - 1), (sx + d * span * 0.58, sy + 1), mid2, 8)
    pts += cubic(mid2, (sx + d * span * 0.34, sy + 3), (sx + d * span * 0.30, sy + 7), base, 8)
    shape(draw, pts, PINK, OUTLINE, 1.7)
    # 蓝紫翼尖（小面积点缀，不复盖整只翼）
    tip_tri = [tip,
               (sx + d * (span + 1), sy - 7 - lift * 0.65),
               (sx + d * (span * 0.84), sy - 9 - lift * 0.72)]
    shape(draw, tip_tri, BLUE, OUTLINE, 0.9)
    # 翼骨高光
    line(draw, [base, (sx + d * span * 0.48, sy - 7 - lift * 0.55), tip], PINK_PALE, 1.1)
    if front:
        line(draw, [mid1, mid2], PINK_DEEP, 0.8)


def tail(draw, cx, cy, phase=0.0, up=False, left=False):
    """长卷尾 + 沿切线方向的蓝紫箭头尾尖"""
    sway = 4 * math.sin(phase)
    if up:
        start = (cx + 10, cy + 22)
        p1 = (cx + 32, cy + 8)
        p2 = (cx + 28, cy - 22 + sway)
        end = (cx + 14, cy - 33 + sway)
    elif left:
        start = (cx + 18, cy + 22)
        p1 = (cx + 30, cy + 39 + sway)
        p2 = (cx - 6, cy + 45 + sway)
        end = (cx - 38, cy + 27 + sway)
    else:
        start = (cx + 16, cy + 22)
        p1 = (cx + 35, cy + 39 + sway)
        p2 = (cx + 8, cy + 48 + sway)
        end = (cx - 27, cy + 38 + sway)
    pts = cubic(start, p1, p2, end, 28)
    line(draw, pts, OUTLINE, 9.0)
    line(draw, pts, PINK, 6.8)
    line(draw, pts[:18], PINK_PALE, 1.8)
    # 尾端蓝色段
    line(draw, pts[-7:], BLUE, 6.8)
    # 箭头方向与尾尖切线一致
    ex, ey = end
    tx, ty = pts[-1][0] - pts[-3][0], pts[-1][1] - pts[-3][1]
    d = math.hypot(tx, ty) or 1.0
    dx, dy = tx / d, ty / d
    nx, ny = -dy, dx
    ax, ay = ex + dx * 9.5, ey + dy * 9.5
    tri = [(ax, ay), (ex + nx * 7.5, ey + ny * 7.5), (ex - nx * 7.5, ey - ny * 7.5)]
    shape(draw, tri, BLUE, OUTLINE, 1.4)
    shape(draw, [(ax, ay), (ex + nx * 7.5, ey + ny * 7.5), (ex + dx * 2, ey + dy * 2)], BLUE_PALE, None)


def body(draw, cx, cy, rx=33, ry=31, face_shift=0.0, shade=0.0):
    """粉白渐变圆身体 + 粉色兜帽"""
    bx0, by0, bx1, by1 = (cx - rx) * S, (cy - ry) * S, (cx + rx) * S, (cy + ry) * S
    mask = Image.new("L", (PX, PX), 0)
    ImageDraw.Draw(mask).ellipse([bx0, by0, bx1, by1], fill=255)
    grad = Image.new("RGBA", (PX, PX), (0, 0, 0, 0))
    gd = ImageDraw.Draw(grad)
    y0, y1 = int(by0), int(by1)
    for y in range(y0, y1 + 1):
        t = (y - by0) / max(1, (by1 - by0))
        if t < 0.20:
            col = mix(PINK, PINK_PALE, t / 0.20)
        elif t < 0.34:
            col = mix(PINK_PALE, CREAM, (t - 0.20) / 0.14)
        elif t < 0.66:
            col = CREAM
        elif t < 0.84:
            col = mix(CREAM, PINK_PALE, (t - 0.66) / 0.18)
        else:
            col = mix(PINK_PALE, PINK, (t - 0.84) / 0.16)
        gd.line([(int(bx0), y), (int(bx1), y)], fill=col)
    # 柔和高光与下缘阴影
    gd.ellipse([(cx - rx * 0.72) * S, (cy - ry * 0.62) * S, (cx - rx * 0.05) * S, (cy - ry * 0.12) * S],
               fill=(255, 255, 255, 110))
    gd.ellipse([(cx - rx * 0.85) * S, (cy + ry * 0.28) * S, (cx + rx * 0.6) * S, (cy + ry * 1.1) * S],
               fill=(205, 196, 222, 70))
    return mask, grad


def composite_body(canvas, draw, cx, cy, rx=33, ry=31):
    mask, grad = body(draw, cx, cy, rx, ry)
    canvas.paste(grad, (0, 0), mask)
    draw.ellipse([(cx - rx) * S, (cy - ry) * S, (cx + rx) * S, (cy + ry) * S],
                 outline=OUTLINE, width=max(1, round(1.9 * S)))
    # 兜帽：环绕脸颊上缘的粉色带，额头中央微微下压
    hood_outer = arc_points(cx, cy, rx - 1.8, ry - 1.8, math.pi * 1.03, math.pi * 1.97, 28)
    hood_inner = arc_points(cx, cy + 3, rx - 8.5, ry - 10.5, math.pi * 1.97, math.pi * 1.03, 28)
    hood_inner[len(hood_inner) // 2] = (cx, cy - ry + 15.5)
    shape(draw, hood_outer + hood_inner, PINK, None)
    line(draw, hood_inner, PINK_DEEP, 1.0)


def eye(draw, ex, ey, style="smug", side=1, look=0.0):
    """半眯坏笑眼 + 蓝紫泪光（异色恶魔叮的招牌神态）"""
    if style == "closed":
        line(draw, cubic((ex - 6, ey + 1), (ex - 2, ey + 5), (ex + 2, ey + 5), (ex + 6, ey + 1), 10),
             OUTLINE, 1.9)
        return
    if style == "blink":
        line(draw, [(ex - 6, ey), (ex + 6, ey)], OUTLINE, 2.0)
        return
    if style == "happy":
        line(draw, cubic((ex - 6, ey + 3), (ex - 3, ey - 3), (ex + 3, ey - 3), (ex + 6, ey + 3), 12),
             OUTLINE, 2.0)
        return
    ry = 8.5 if style == "wide" else 7.2
    ellipse(draw, ex, ey + 1, 5.8, ry, WHITE, OUTLINE, 1.4)
    ellipse(draw, ex + look * 1.8, ey + 2.5, 3.4, ry * 0.56, BLUE, None)
    ellipse(draw, ex + look * 1.8 - 1.0, ey + 0.8, 1.1, 1.3, WHITE, None)
    # 覆盖上半眼球的奶油色眼睑 + 倾斜粗眼线：内侧压低，形成坏笑眯眼
    if side < 0:
        lid = cubic((ex - 7, ey - 5.8), (ex - 2, ey - 6.5), (ex + 3, ey - 2.2), (ex + 7, ey - 0.2), 12)
    else:
        lid = cubic((ex - 7, ey - 0.2), (ex - 3, ey - 2.2), (ex + 2, ey - 6.5), (ex + 7, ey - 5.8), 12)
    lid_fill = [(ex - 7, ey - 11)] + lid + [(ex + 7, ey - 11)]
    shape(draw, lid_fill, CREAM, None)
    line(draw, lid, OUTLINE, 2.6)
    # 泪滴状蓝紫泪光：竖在眼外侧下方
    tx = ex + side * 5.3
    ty = ey + 3.5
    teardrop = cubic((tx, ty - 4.0), (tx + side * 2.0, ty - 1.2), (tx + side * 1.9, ty + 3.4), (tx, ty + 3.4), 8)
    teardrop += cubic((tx, ty + 3.4), (tx - side * 1.9, ty + 3.4), (tx - side * 2.0, ty - 1.2), (tx, ty - 4.0), 8)
    shape(draw, teardrop, BLUE_PALE, None)


def mouth(draw, mx, my, style="smirk"):
    if style == "none":
        return
    if style == "sleep":
        ellipse(draw, mx, my + 1, 2.6, 2.0, PINK_DEEP, OUTLINE, 0.8)
        return
    if style == "smirk":
        line(draw, cubic((mx - 6, my + 1), (mx - 2, my + 3), (mx + 3, my + 2), (mx + 7, my - 1), 10),
             OUTLINE, 1.5)
        shape(draw, [(mx + 4, my + 1.5), (mx + 6, my + 1), (mx + 5, my + 4)], WHITE, OUTLINE, 0.8)
        return
    # 张嘴坏笑：深梅色口腔 + 粉舌 + 小尖牙
    w = 8.5 if style == "open" else 10.5
    h = 6.0 if style == "open" else 7.5
    pts = arc_points(mx, my, w, h, 0.0, math.pi, 18) + [(mx + w, my)]
    shape(draw, pts, MOUTH, OUTLINE, 1.4)
    ellipse(draw, mx, my + h * 0.45, w * 0.58, h * 0.42, TONGUE, None)
    shape(draw, [(mx - w * 0.72, my + 0.5), (mx - w * 0.38, my + 0.5), (mx - w * 0.55, my + 3.6)], WHITE, OUTLINE, 0.7)
    shape(draw, [(mx + w * 0.72, my + 0.5), (mx + w * 0.38, my + 0.5), (mx + w * 0.55, my + 3.6)], WHITE, OUTLINE, 0.7)


def paw(draw, px, py, style="normal", side=1):
    if style == "swipe":
        px += side * 9
        py -= 6
    elif style == "reach":
        px += side * 12
        py -= 2
    elif style == "tucked":
        py += 2
    ellipse(draw, px, py, 6.2, 5.0, CREAM, OUTLINE, 1.5)
    line(draw, [(px - 1, py + 2), (px + 1.5, py + 2)], PINK_PALE, 1.0)


def draw_character(canvas, draw, cx=64, cy=64, *, view="front", bob=0.0, tilt=0.0,
                   wing=0.0, tail_phase=0.0, eye_style="smug", mouth_style="smirk",
                   paw_l="normal", paw_r="normal", extras=None, squash=(1.0, 1.0)):
    """在 128×128 单元中绘制异色恶魔叮。"""
    extras = extras or []
    cx, cy = cx, cy + bob
    rx, ry = 32 * squash[0], 30 * squash[1]

    # 局部离屏层，便于整体倾斜
    layer = Image.new("RGBA", (PX, PX), (0, 0, 0, 0))
    ld = ImageDraw.Draw(layer)

    # 1) 尾巴（背后）
    tail(ld, cx, cy, tail_phase, up=view.startswith("n"), left=(view.endswith("w") or view == "left"))

    # 2) 后侧猫耳与后翼
    ear(ld, cx - 17, cy - ry + 10, -2.5, 9, 18)
    ear(ld, cx + 17, cy - ry + 10, 2.5, 9, 18)
    if view == "back" or view.startswith("n"):
        bat_wing(ld, cx - 24, cy - 8, -1, wing, tiny=False)
        bat_wing(ld, cx + 24, cy - 8, 1, wing, tiny=False)

    # 3) 身体（渐变 + 兜帽）
    composite_body(layer, ld, cx, cy, rx, ry)

    # 4) 正面/侧面细节
    shift = {"front": 0, "front_left": -5, "front_right": 5, "left": -8, "right": 8}.get(view, 0)
    if not view.startswith("n"):
        # 后侧蝙蝠翼（仅非背面）
        if view != "back":
            bat_wing(ld, cx - 24, cy - 6, -1, wing, tiny=view.endswith("w") or view == "left")
        # 腮红
        ellipse(ld, cx + shift - 20, cy + 4, 5.0, 3.0, (248, 175, 192, 130), None)
        ellipse(ld, cx + shift + 20, cy + 4, 5.0, 3.0, (248, 175, 192, 130), None)
        # 眼睛
        if view in ("left", "front_left", "right", "front_right"):
            ex1, ex2 = cx + shift - 11, cx + shift + 11
            if view in ("left", "front_left"):
                eye(ld, ex1 - 2, cy - 4, eye_style, -1, -0.6)
                eye(ld, ex2 - 2, cy - 4, eye_style, 1, -0.6)
            else:
                eye(ld, ex1 + 2, cy - 4, eye_style, -1, 0.6)
                eye(ld, ex2 + 2, cy - 4, eye_style, 1, 0.6)
        else:
            eye(ld, cx - 12, cy - 4, eye_style, -1, 0)
            eye(ld, cx + 12, cy - 4, eye_style, 1, 0)
        mouth(ld, cx + shift, cy + 8, mouth_style)
        # 前爪
        paw(ld, cx + shift - 25, cy + 11, paw_l, -1)
        paw(ld, cx + shift + 25, cy + 11, paw_r, 1)
        # 靠前的右翼（压在身体边缘上，参考图特征）
        if view != "left":
            bat_wing(ld, cx + 24, cy + 6, 1, wing * 0.7, front=True, tiny=True)
    elif view == "back":
        line(ld, arc_points(cx, cy + 4, 14, 8, 0.15 * math.pi, 0.85 * math.pi, 12), PINK_DEEP, 1.2)

    # 整体倾斜
    if abs(tilt) > 0.01:
        layer = layer.rotate(tilt, resample=Image.Resampling.BICUBIC, center=(cx * S, cy * S))
    canvas.alpha_composite(layer)

    # 5) 特效（不随身体旋转）
    for ex in extras:
        if ex == "sparkle":
            star(draw, cx + 38, cy - 30, 7, 2.2, SPARKLE)
            star(draw, cx - 38, cy + 18, 4.5, 1.4, BLUE_PALE)
        elif ex == "sparkle_big":
            star(draw, cx + 36, cy - 32, 10, 3.0, SPARKLE)
            star(draw, cx - 36, cy - 20, 7, 2.2, BLUE_PALE)
            star(draw, cx + 32, cy + 26, 5, 1.6, PINK_PALE)
        elif ex == "heart":
            heart(draw, cx + 36, cy - 30, 8, PINK)
            heart(draw, cx - 36, cy - 18, 6, BLUE_PALE)
        elif ex == "zzz":
            fnt = load_font(13)
            draw.text(((cx + 26) * S, (cy - 34) * S), "z", font=fnt, fill=BLUE_DEEP)
            fnt2 = load_font(9)
            draw.text(((cx + 36) * S, (cy - 44) * S), "z", font=fnt2, fill=BLUE)
        elif ex == "bubble":
            draw_bubble(draw, cx + 34, cy - 34)
        elif ex == "ring":
            pts = arc_points(cx, cy, 44, 40, -0.4 * math.pi, 0.8 * math.pi, 32)
            line(draw, pts, BLUE_PALE, 2.2)
            star(draw, cx + 40, cy - 20, 6, 2, SPARKLE)


def load_font(size):
    for path in (r"C:\Windows\Fonts\msyhbd.ttc", r"C:\Windows\Fonts\msyh.ttc", r"C:\Windows\Fonts\simhei.ttf"):
        if os.path.isfile(path):
            return ImageFont.truetype(path, size * S)
    return ImageFont.load_default()


def draw_bubble(draw, bx, by):
    """「嘿嘿~」恶作剧气泡"""
    fnt = load_font(11)
    box = [(bx - 20) * S, (by - 12) * S, (bx + 22) * S, (by + 9) * S]
    draw.rounded_rectangle(box, radius=7 * S, fill=WHITE, outline=OUTLINE, width=max(1, round(1.4 * S)))
    shape(draw, [(bx - 10, by + 8), (bx - 16, by + 15), (bx - 3, by + 9)], WHITE, OUTLINE, 1.2)
    draw.text(((bx - 15) * S, (by - 10) * S), "嘿嘿!", font=fnt, fill=PINK_DEEP)


def make_frame(kind, i, n):
    img = Image.new("RGBA", (PX, PX), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    t = i / n
    wave = math.sin(2 * math.pi * t)
    bob = 1.6 * wave
    wing = 0.55 * wave
    tail_phase = 2 * math.pi * t
    kw = dict(bob=bob, wing=wing, tail_phase=tail_phase)

    if kind == "idle":
        eye_style = "blink" if i == 5 else "smug"
        draw_character(img, draw, **kw, eye_style=eye_style, mouth_style="smirk" if i % 4 else "open", extras=["sparkle"] if i == 2 else None)
    elif kind in ("move_e", "move_w", "move_ne", "move_nw", "move_n", "move_s", "move_se", "move_sw"):
        view = {
            "move_e": "right", "move_w": "left", "move_ne": "back_right", "move_nw": "back_left",
            "move_n": "back", "move_s": "front", "move_se": "front_right", "move_sw": "front_left",
        }[kind]
        fast = 2.2 * wave
        kw.update(bob=-2.2 * abs(wave), wing=fast, tail_phase=2 * math.pi * t)
        draw_character(img, draw, **kw, view=view, tilt=(-6 if "w" in kind or "nw" in kind or "sw" in kind else 6 if "e" in kind or "ne" in kind or "se" in kind else 0),
                       eye_style="smug", mouth_style="smirk", extras=["sparkle"] if i in (1, 5) else None)
    elif kind == "rest":
        draw_character(img, draw, bob=5 + 0.8 * wave, wing=-0.45, tail_phase=0.3 * wave,
                       eye_style="closed", mouth_style="sleep", paw_l="tucked", paw_r="tucked",
                       squash=(1.06, 0.90), extras=["zzz"])
    elif kind == "click_left":
        k = math.sin(math.pi * min(1.0, i / 4))
        draw_character(img, draw, bob=-3 * k, wing=0.8 * k, tilt=-8 * k,
                       eye_style="wide" if i < 5 else "smug", mouth_style="open" if 2 <= i <= 5 else "smirk",
                       paw_l="swipe" if i < 6 else "normal",
                       extras=["sparkle_big"] if 2 <= i <= 6 else None)
    elif kind == "click_right":
        k = math.sin(math.pi * min(1.0, i / 4))
        draw_character(img, draw, bob=-3 * k, wing=1.0 * k, tilt=8 * k,
                       eye_style="smug", mouth_style="grin" if 2 <= i <= 6 else "smirk",
                       paw_r="swipe" if i < 6 else "normal",
                       extras=["heart"] if 3 <= i <= 7 else None)
    elif kind == "click_middle":
        k = math.sin(math.pi * t)
        draw_character(img, draw, bob=-10 * k, wing=1.2 * k, tilt=14 * math.sin(2 * math.pi * t),
                       eye_style="happy", mouth_style="grin", paw_l="reach", paw_r="reach",
                       squash=(1.0 - 0.06 * k, 1.0 + 0.08 * k), extras=["sparkle_big"])
    elif kind == "scroll_up":
        draw_character(img, draw, bob=-3 - i * 0.5, wing=1.0 * wave, tilt=-5,
                       eye_style="wide", mouth_style="open", extras=["sparkle"] if i % 2 == 0 else None)
    elif kind == "scroll_down":
        draw_character(img, draw, bob=3 + i * 0.5, wing=-0.7, tilt=7,
                       eye_style="smug", mouth_style="smirk", tail_phase=tail_phase)
    elif kind == "shake":
        draw_character(img, draw, bob=1.5 * wave, wing=0.9 * wave, tilt=16 * wave,
                       eye_style="wide" if i % 2 else "happy", mouth_style="grin", extras=["sparkle"])
    elif kind == "probe":
        k = math.sin(math.pi * t)
        draw_character(img, draw, bob=-2 * k, tilt=-9 * k, wing=0.3 * k,
                       view="front_right", eye_style="wide", mouth_style="smirk", paw_r="reach")
    elif kind == "backstep":
        draw_character(img, draw, bob=2.0 * abs(wave), tilt=5 * wave, wing=0.3 * wave,
                       view="front_left", eye_style="smug", mouth_style="smirk", paw_l="tucked")
    elif kind == "stretch":
        k = 0.5 + 0.5 * wave
        draw_character(img, draw, bob=-3, tilt=-10, wing=0.4 * k,
                       view="front_right", eye_style="wide", mouth_style="open", paw_l="reach", paw_r="reach",
                       squash=(1.12, 0.90))
    elif kind == "grin":
        k = math.sin(math.pi * t)
        draw_character(img, draw, bob=-4 * k, wing=0.8 * k, tilt=5 * wave,
                       eye_style="happy", mouth_style="grin", extras=["heart"] if i >= 3 else ["sparkle"])
    elif kind == "meow":
        draw_character(img, draw, bob=-2 * abs(wave), wing=0.6 * wave,
                       eye_style="happy" if i < 5 else "smug", mouth_style="open" if i < 5 else "grin",
                       extras=["bubble"])
    elif kind == "loading":
        draw_character(img, draw, bob=1.5 * wave, wing=0.4 * wave,
                       eye_style="smug", mouth_style="smirk", extras=["ring"])
        star(ImageDraw.Draw(img), 64 + 40 * math.cos(2 * math.pi * t), 64 + 36 * math.sin(2 * math.pi * t),
             6, 2, BLUE_PALE)
    elif kind == "dance":
        draw_character(img, draw, bob=-6 * abs(wave), wing=1.1 * wave, tilt=12 * wave,
                       eye_style="happy", mouth_style="grin", paw_l="swipe" if i % 2 == 0 else "normal",
                       paw_r="swipe" if i % 2 == 1 else "normal", extras=["sparkle_big"])
    return img.resize((FRAME, FRAME), Image.Resampling.LANCZOS)


# 行布局：每行 8 帧
ROWS_SPEC = [
    ("idle", 2.5, True),
    ("move_e", 10.0, True),
    ("move_w", 10.0, True),
    ("move_n", 10.0, True),
    ("move_s", 10.0, True),
    ("move_ne", 10.0, True),
    ("move_nw", 10.0, True),
    ("move_se", 10.0, True),
    ("move_sw", 10.0, True),
    ("rest", 2.0, True),
    ("click_left", 24.0, False),
    ("click_right", 24.0, False),
    ("click_middle", 20.0, False),
    ("scroll_up", 14.0, True),
    ("scroll_down", 14.0, True),
    ("shake", 16.0, True),
    ("probe", 25.0, False),
    ("backstep", 10.0, True),
    ("stretch", 10.0, True),
    ("grin", 12.0, False),
    ("meow", 10.0, False),
    ("loading", 10.0, True),
    ("dance", 10.0, True),
]


def main():
    sheet = Image.new("RGBA", (FRAME * COLS, FRAME * ROWS), (0, 0, 0, 0))
    animations = {}
    for row, (kind, fps, looping) in enumerate(ROWS_SPEC):
        for i in range(COLS):
            frame = make_frame(kind, i, COLS)
            sheet.paste(frame, (i * FRAME, row * FRAME))
        animations[kind] = {"row": row, "frames": COLS, "fps": fps, "looping": looping}

    # 映射八方向（正反方向单独绘制，不依赖 flip_x）
    sheet_path = os.path.join(ROOT, "sprite.png")
    sheet.save(sheet_path, optimize=True)

    meta = {
        "sheet_width": FRAME * COLS,
        "sheet_height": FRAME * ROWS,
        "frame_width": FRAME,
        "frame_height": FRAME,
        "animations": animations,
        "behavior": {
            "personality": {"curiosity": 0.82, "stamina": 0.56, "pace": 1.05, "watch_secs": 0.2},
            "initial_mood": "坏笑",
            "hover_after": 1.6,
            "turn_radius": 80,
            "sleep_timing": {"rest": 2.8, "wake": 1.8},
            "moods": {
                "盯上": {"curiosity": 0.92, "pace": 1.15},
                "得意": {"curiosity": 0.95, "pace": 1.28},
                "犯困": {"curiosity": 0.16, "pace": 0.72},
            },
            "rules": [
                {"on": "click_left", "set_mood": "盯上"},
                {"on": "double_click", "when": {"mood": "盯上"}, "cooldown": 3,
                 "set_mood": "得意", "play": [
                     {"clip": "grin", "seconds": 0.66},
                     {"clip": "click_middle", "seconds": 0.40},
                 ]},
                {"on": "click_right", "set_mood": "得意", "play": [
                    {"clip": "idle", "seconds": 0.24},
                    {"clip": "grin", "seconds": 0.66},
                ]},
                {"on": "click_middle", "when": {"mood": "得意", "min_energy": 0.3},
                 "chance": 0.45, "cooldown": 4, "play": [
                     {"clip": "click_middle", "seconds": 0.40},
                     {"clip": "dance", "seconds": 0.80},
                 ]},
                {"on": "circle", "cooldown": 5, "set_mood": "得意", "play": [
                    {"clip": "dance", "seconds": 0.80},
                    {"clip": "grin", "seconds": 0.66},
                ]},
                {"on": "hover", "set_mood": "坏笑"},
                {"on": "sleep", "set_mood": "犯困"},
                {"on": "wake", "set_mood": "坏笑"},
                {"on": "meow", "play": [{"clip": "meow", "seconds": 0.80}]},
                {"on": "loading", "play": [{"clip": "loading", "seconds": 0.80}]},
            ],
        },
    }
    with open(os.path.join(ROOT, "sprite.json"), "w", encoding="utf-8") as f:
        json.dump(meta, f, ensure_ascii=False, indent=2)

    # 32×32 托盘图标：取待机首帧缩放并锐化，与皮肤形象一致
    icon = make_frame("idle", 0, COLS)
    icon = icon.resize((32, 32), Image.Resampling.LANCZOS)
    icon = icon.filter(ImageFilter.UnsharpMask(radius=0.6, percent=170, threshold=2))
    icon.save(ICON_PATH, optimize=True)
    print(f"sprite.png: {sheet.size}, sprite.json: {len(animations)} clips, icon: {ICON_PATH}")

    # 关键帧预览拼图（仅开发检查用，不属于皮肤包）
    names = [r[0] for r in ROWS_SPEC]
    preview = Image.new("RGBA", (FRAME * 4, FRAME * 3), (243, 239, 227, 255))
    showcase = ["idle", "move_e", "move_w", "move_n", "rest", "click_left",
                "click_right", "click_middle", "grin", "meow", "dance", "shake"]
    for idx, kind in enumerate(showcase):
        row, col = divmod(idx, 4)
        r = names.index(kind)
        preview.paste(sheet.crop((3 * FRAME, r * FRAME, 4 * FRAME, (r + 1) * FRAME)),
                      (col * FRAME, row * FRAME))
    preview.save(os.path.join(ROOT, "..", "..", "_preview_shiny_emoding.png"))


if __name__ == "__main__":
    main()
