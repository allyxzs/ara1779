#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL, mirroring the dark
whistle UI (accent #facc15). Deterministic, offline."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT = os.path.join(os.path.dirname(__file__), "..")
ASSETS = os.path.join(ROOT, "assets")
ACCENT, ACCENT2, BG = (250, 204, 21), (251, 113, 133), (23, 18, 4)
CARD, TEXT, MUTED = (24, 30, 36), (244, 246, 248), (185, 198, 207)
FONT = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
def font(size, bold=False):
    return ImageFont.truetype(BOLD if bold else FONT, size)
MOTIF = "whistle"
def motif(d, box, t):
    x0, y0, x1, y1 = box; w, h = x1-x0, y1-y0
    d.rounded_rectangle(box, radius=20, fill=CARD, outline=ACCENT, width=2)
    if MOTIF == "flywheel":
        cx, cy, r = x0+w*0.3, y0+h/2, h*0.36
        d.ellipse([cx-r, cy-r, cx+r, cy+r], outline=ACCENT, width=7)
        for i in range(6):
            ang = t*2 + i*math.pi/3
            d.line([cx, cy, cx+r*math.cos(ang), cy+r*math.sin(ang)], fill=ACCENT, width=5)
        d.ellipse([cx-9, cy-9, cx+9, cy+9], fill=ACCENT2)
        pts = [(x0+w*0.52+i*w*0.045, y1-30-120*(1-math.exp(-i/3.0))) for i in range(11)]
        d.line(pts, fill=ACCENT2, width=5)
    elif MOTIF == "boat":
        d.polygon([(x0+30,y0+h*0.66),(x1-30,y0+h*0.58),(x1-60,y0+h*0.78),(x0+60,y0+h*0.82)], fill=ACCENT)
        for i in range(9):
            cx = x0+80+i*(w-190)/8; bob = 5*math.sin(t*4+i)
            d.ellipse([cx-11,y0+h*0.42+bob,cx+11,y0+h*0.42+22+bob], fill=ACCENT)
            d.line([cx,y0+h*0.52+bob,cx-18,y0+h*0.72], fill=ACCENT2, width=5)
        cx, cy = x1-62, y0+h*0.3; r = 30+4*math.sin(t*6)
        d.ellipse([cx-r,cy-r,cx+r,cy+r], outline=ACCENT2, width=7)
        d.ellipse([cx-7,cy-7,cx+7,cy+7], fill=ACCENT2)
    elif MOTIF == "frame":
        m, L = 26, 54
        for (cx,cy,dx,dy) in [(x0+m,y0+m,1,1),(x1-m,y0+m,-1,1),(x0+m,y1-m,1,-1),(x1-m,y1-m,-1,-1)]:
            d.line([cx+dx*L,cy,cx,cy,cx,cy+dy*L], fill=ACCENT, width=8)
        ly = y0+h*0.66
        d.line([x0+w*0.2,ly,x1-w*0.2,ly], fill=ACCENT2, width=9)
        for fx in (0.24, 0.72):
            d.rounded_rectangle([x0+w*fx,ly-58,x0+w*fx+26,ly+58], radius=5, fill=ACCENT)
        cx, cy = x0+w/2, y0+h*0.34
        d.ellipse([cx-20,cy-20,cx+20,cy+20], outline=ACCENT2, width=6)
        d.line([cx,cy+20,cx,ly], fill=ACCENT2, width=6)
        if int(t*2)%2==0: d.ellipse([x1-58,y0+40,x1-40,y0+58], fill=(248,113,113))
    elif MOTIF == "whistle":
        d.rounded_rectangle([x0+50,y0+44,x0+140,y0+190], radius=10, fill=(250,204,21))
        d.rounded_rectangle([x0+170,y0+44,x0+260,y0+190], radius=10, fill=(239,68,68))
        cx, cy = x0+w*0.72, y0+h*0.58
        d.ellipse([cx-58,cy-52,cx+58,cy+52], fill=ACCENT)
        d.rectangle([cx-96,cy-66,cx-30,cy-38], fill=ACCENT2)
        d.ellipse([cx-16,cy-16,cx+16,cy+16], fill=BG)
        for i in range(3):
            r = 66+i*22+8*math.sin(t*5)
            d.arc([cx-r,cy-r,cx+r,cy+r], start=-50, end=50, fill=ACCENT2, width=4)
    else:
        for i in range(12):
            cx = x0+36+(i%4)*(w-72)/4; cy = y0+30+(i//4)*(h-60)/3
            col = ACCENT if i%3==0 else ACCENT2
            if i == int(t*3)%12: col = TEXT
            d.rounded_rectangle([cx,cy,cx+(w-72)/4-14,cy+(h-60)/3-14], radius=9, fill=col)
def frame(t, W=1200, H=675):
    img = Image.new("RGB", (W,H), BG); d = ImageDraw.Draw(img)
    d.text((48,38), "ARA 1779", font=font(30,True), fill=ACCENT)
    d.text((48,78), 'Referee Decision Notebook', font=font(44,True), fill=TEXT)
    d.text((48,136), 'Positioning, signals and match control — reviewed calmly after the whistle.', font=font(23), fill=MUTED)
    motif(d, (48,196,760,560), t)
    labels = ["12'", "34'", "58'", "77'", "88'"]
    for i,lb in enumerate(labels[:5]):
        y = 210+i*72
        d.rounded_rectangle([792,y,1152,y+58], radius=14, fill=CARD, outline=(60,72,82), width=1)
        d.text((814,y+16), lb[:22], font=font(22,True), fill=TEXT)
        bw = 60+ (i*47+int(t*40))%180
        d.rounded_rectangle([980,y+20,980+bw,y+38], radius=8, fill=ACCENT if i%2==0 else ACCENT2)
    d.text((48,592), "127.0.0.1:17790 · EN / PT / ES · local & private", font=font(22), fill=MUTED)
    return img
def main():
    os.makedirs(ASSETS, exist_ok=True)
    frame(0.5).save(os.path.join(ASSETS,"print.png"))
    frames = [frame(i/8).resize((800,450)) for i in range(12)]
    frames[0].save(os.path.join(ASSETS,"demo.gif"), save_all=True, append_images=frames[1:], duration=140, loop=0)
    print("assets ok")
if __name__ == "__main__":
    main()
