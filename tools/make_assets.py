#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL), reflecting the dark UI."""
from PIL import Image, ImageDraw, ImageFont
import os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..","assets")
def _rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
BG="#0b1026"; AC="#6366f1"; AC2="#38bdf8"
def font(s):
    for p in ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"):
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(step):
    im=Image.new("RGB",(1200,675),BG); dr=ImageDraw.Draw(im,"RGBA")
    for i in range(14):
        x=40+i*82; dr.line([(x,0),(x-120,675)],fill=_rgb(AC)+(28,),width=10)
    dr.rounded_rectangle([60,55,1140,620],radius=36,fill=(255,255,255,18),outline=AC,width=3)
    dr.text((100,90),"ARA 1359",font=font(54),fill="#f8fafc")
    dr.text((100,160),"Craft Atelier",font=font(40),fill=AC2)
    dr.text((100,220),"Weave a craft-inspired project, thread by thread.",font=font(26),fill="#cbd5e1")
    vals=[0.55,0.82,0.68,0.93,0.74]
    for i,v in enumerate(vals):
        x=110+i*200; h=int(230*v*(0.35+0.65*min(1,step/5)))
        dr.rounded_rectangle([x,560-h,x+130,560],radius=18,fill=AC if i%2==0 else AC2)
        dr.text((x+18,575),str(int(v*100)),font=font(30),fill="#f8fafc")
    for i,lab in enumerate(("EN","PT","ES")):
        x=930+i*70; dr.rounded_rectangle([x,90,x+58,132],radius=20,fill=AC if i==0 else (255,255,255,30))
        dr.text((x+13,99),lab,font=font(20),fill="#ffffff")
    return im
os.makedirs(ROOT,exist_ok=True)
frame(5).save(os.path.join(ROOT,"print.png"))
frames=[frame(i) for i in range(1,7)]
frames[0].save(os.path.join(ROOT,"demo.gif"),save_all=True,append_images=frames[1:],duration=260,loop=0)
print("assets ok")
