#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif with PIL (deterministic).
Mirrors the real dark UI: accent #f97316, variant clock, fixed demo values."""
from pathlib import Path
from PIL import Image, ImageDraw, ImageFont
ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "assets"
ACC = tuple(int("f97316"[i:i+2], 16) for i in (0, 2, 4))
BG, PANEL, LINE, TEXT, MUTED = (7,10,18), (17,24,39), (51,65,85), (238,242,255), (165,180,207)
TITLE, SUB, BIG, BIGLAB = 'Overtime Calculator', 'Overtime, night-shift and Sunday pay, by the dial', '960', 'Total extras this month (demo)'
ROWS = [['Overtime 50%', '480'], ['Overtime 100%', '240'], ['Night premium', '80'], ['Sunday premium', '160']]
VARIANT = 'clock'

def font(size, bold=False):
    for n in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else
              "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if Path(n).exists(): return ImageFont.truetype(n, size)
    return ImageFont.load_default()

def frame(step=0):
    w, h = 1280, 800
    img = Image.new("RGB", (w, h), BG); d = ImageDraw.Draw(img, "RGBA")
    d.ellipse([w-520, -280, w+180, 320], fill=ACC + (52,))
    d.ellipse([-280, 420, 320, 900], fill=(59,130,246,42))
    d.rounded_rectangle([48,40,116,108], 16, fill=ACC)
    d.text((82,74), "07", font=font(30, True), fill=(11,15,26), anchor="mm")
    d.text((136,44), "ARA 1507 \u00b7 " + TITLE, font=font(38, True), fill=TEXT)
    d.text((138,96), SUB, font=font(19), fill=MUTED)
    x = w - 268
    d.rounded_rectangle([x,44,x+220,92], 24, fill=PANEL, outline=LINE, width=2)
    for i, lab in enumerate(["EN","PT","ES"]):
        bx = x + 8 + i*70
        if i == 0: d.rounded_rectangle([bx,52,bx+62,84], 16, fill=ACC)
        d.text((bx+31,68), lab, font=font(17, True), fill=(11,15,26) if i==0 else MUTED, anchor="mm")
    # hero variant
    hx, hy, hw, hh = 48, 150, 560, 430
    d.rounded_rectangle([hx,hy,hx+hw,hy+hh], 24, fill=PANEL, outline=LINE, width=2)
    if VARIANT == "clock":
        cx, cy, r = hx+hw//2, hy+200, 150
        d.pieslice([cx-r,cy-r,cx+r,cy+r], -90, 45, fill=ACC)
        d.pieslice([cx-r,cy-r,cx+r,cy+r], 45, 110, fill=(250,204,21))
        d.pieslice([cx-r,cy-r,cx+r,cy+r], 110, 270, fill=(51,65,85))
        d.ellipse([cx-104,cy-104,cx+104,cy+104], fill=BG)
        d.text((cx,cy-16), "1.5x", font=font(52, True), fill=ACC, anchor="mm")
        d.text((cx,cy+34), "overtime premium", font=font(17), fill=MUTED, anchor="mm")
    elif VARIANT == "beach":
        for i in range(30):
            cx = hx + 34 + (i % 10) * 52; cy = hy + 46 + (i // 10) * 92
            col = ACC if i < 20 else (253,224,171)
            d.rounded_rectangle([cx,cy,cx+42,cy+72], 10, fill=col)
            d.text((cx+21,cy+36), str(i+1), font=font(17, True), fill=(6,32,43), anchor="mm")
        d.ellipse([hx+hw-120,hy+hh-110,hx+hw-40,hy+hh-30], fill=(251,146,60))
    elif VARIANT == "timecard":
        for i,(lab,val) in enumerate(ROWS):
            cx = hx + 30 + (i % 2) * 262; cy = hy + 34 + (i // 2) * 196
            d.rounded_rectangle([cx,cy,cx+238,cy+168], 16, fill=(10,15,28), outline=LINE, width=2)
            d.rectangle([cx,cy,cx+238,cy+12], fill=ACC)
            d.ellipse([cx+20,cy+30,cx+38,cy+48], outline=ACC, width=3)
            d.text((cx+20,cy+66), lab, font=font(21, True), fill=TEXT)
            d.text((cx+20,cy+104), val, font=font(19), fill=ACC)
    elif VARIANT == "payslip":
        d.rounded_rectangle([hx+60,hy+34,hx+420,hy+396], 14, fill=(10,15,28), outline=LINE, width=2)
        for i,(lab,val) in enumerate(ROWS):
            y = hy + 84 + i*76
            d.text((hx+92,y), lab, font=font(20), fill=MUTED)
            d.text((hx+392,y), val, font=font(20, True), fill=TEXT, anchor="ra")
            d.line([hx+92,y+36,hx+392,y+36], fill=LINE, width=2)
        d.ellipse([hx+330,hy+150,hx+500,hy+320], outline=ACC, width=12)
        d.line([hx+472,hy+292,hx+540,hy+360], fill=ACC, width=16)
    else:  # ledger
        for i,(lab,val) in enumerate(ROWS):
            y = hy + 62 + i*88
            d.text((hx+36,y), lab, font=font(23), fill=TEXT)
            d.text((hx+hw-36,y), val, font=font(23, True), fill=ACC, anchor="ra")
            d.line([hx+36,y+44,hx+hw-36,y+44], fill=LINE, width=2)
    # result panel
    px, py, pw = 648, 150, 584
    d.rounded_rectangle([px,py,px+pw,py+430], 24, fill=PANEL, outline=LINE, width=2)
    d.text((px+32,py+30), BIGLAB, font=font(19), fill=MUTED)
    d.text((px+32,py+62), BIG, font=font(64, True), fill=ACC)
    for i,(lab,val) in enumerate(ROWS):
        y = py + 176 + i*58
        d.text((px+32,y), lab, font=font(20), fill=TEXT)
        d.text((px+pw-32,y), val, font=font(20, True), fill=TEXT, anchor="ra")
    # animated accent bar
    bw = int((step % 12) / 11 * (pw - 64))
    d.rounded_rectangle([px+32,py+392,px+32+bw,py+404], 6, fill=ACC)
    d.rounded_rectangle([48,624,1232,700], 18, fill=PANEL, outline=ACC, width=2)
    d.text((76,646), "Educational planning tool \u2014 not legal advice; does not replace a lawyer.", font=font(20, True), fill=TEXT)
    d.text((48,730), "127.0.0.1 only \u00b7 zero dependencies \u00b7 EN / PT / ES", font=font(18), fill=MUTED)
    return img

def main():
    ASSETS.mkdir(exist_ok=True)
    frame(11).save(ASSETS / "print.png")
    frames = [frame(i) for i in range(12)]
    frames[0].save(ASSETS / "demo.gif", save_all=True, append_images=frames[1:],
                   duration=140, loop=0)
    print("assets written:", ASSETS / "print.png", ASSETS / "demo.gif")

if __name__ == "__main__":
    main()
