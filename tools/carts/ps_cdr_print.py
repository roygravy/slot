# The print on a blank PlayStation CD-R, measured off Roy's photo straightened (720 px across the
# whole disc, clear rim included): black band with the Compact Disc mark, the PlayStation mark in
# a black square, six dotted fields, labels flush left. Writes assets/ps_cdr_print.png at DISC_D
# (336) square: print only; silver, hub, clear rim and the handwritten title are drawn by
# crates/slot-ui/src/disc.rs. Run: python3 tools/carts/ps_cdr_print.py assets
import sys
from PIL import Image, ImageDraw, ImageFont
OUT=336; K=4; W=720*K          # work in the photo's 720 frame, 4x
HERE=__file__.rsplit('/',1)[0]
FB='/usr/share/fonts/truetype/freefont/FreeSansBold.ttf'
INK=(40,40,44,255); BLACK=(18,18,20,255)
lay=Image.new('RGBA',(W,W),(0,0,0,0)); d=ImageDraw.Draw(lay)
def k(v): return v*K
# band: y 283..443, from behind the hub to past the edge
d.rectangle((k(360),k(283),W,k(443)),fill=BLACK)
cd=Image.open(HERE+'/ps_logos/compact_disc_mask.png').resize((k(85),k(41)),Image.LANCZOS)
sv=Image.new('RGBA',cd.size,(196,198,202,255)); sv.putalpha(cd); lay.alpha_composite(sv,(k(548),k(341)))
# PlayStation square 88..192 x 315..420, glyph 101..181 x 334..396, registered sign beside it
d.rectangle((k(88),k(315),k(193),k(421)),fill=BLACK)
ps=Image.open(HERE+'/ps_logos/ps_logo_mask.png'); ps=ps.crop(ps.getbbox()).resize((k(80),k(62)),Image.LANCZOS)
wh=Image.new('RGBA',ps.size,(214,216,220,255)); wh.putalpha(ps); lay.alpha_composite(wh,(k(101),k(334)))
CAP=12.0; SIZE=CAP/0.73; SQ=0.90        # condensed bold: FreeSans Bold squeezed to the photo's widths
def text(x,base,t,size=SIZE):
    f=ImageFont.truetype(FB,int(round(k(size))))
    w=int(f.getlength(t))+k(4); h=int(k(size)*1.4)
    t_im=Image.new('RGBA',(w,h),(0,0,0,0)); ImageDraw.Draw(t_im).text((0,int(k(size))),t,font=f,fill=INK,anchor='ls')
    t_im=t_im.resize((max(1,int(w*SQ)),h),Image.LANCZOS)
    lay.alpha_composite(t_im,(int(k(x)),int(k(base)-k(size))))
    return x+t_im.width/K
reg=ImageFont.truetype(FB,int(k(10)))
d.text((k(197),k(421)),'®',font=reg,fill=INK,anchor='ls')
# dotted fields: 52 dots from x 194 to 545, labels flush left at 194
def dots(y,x0=194.0,x1=545.0,n=52):
    for i in range(n):
        x=x0+(x1-x0)*i/(n-1); r=1.3
        d.ellipse((k(x-r),k(y-r),k(x+r),k(y+r)),fill=INK)
for y,lab in ((134.5,'1. Title'),(182.0,'2. Licensee Name'),(229.5,'3. Ref.No.'),(549.5,'4. Rec.Date'),(596.5,'5. Ver.No.'),(643.0,'6. Disc Type')):
    dots(y); text(194,y-8,lab)
# disc type boxes and their names on line 6
for bx,name in ((298,'PlayStation'),(422,'PlayStation')):
    d.rectangle((k(bx),k(615),k(bx+19),k(634)),outline=INK,width=int(k(1.4)))
# the PlayStation box is ticked in marker by disc.rs
x=text(322,635,'PlayStation'); text(x+0.5,635,'®',size=8)
x=text(446,635,'PlayStation'); x=text(x+0.5,635,'®',size=8); text(x+1,635,'2')
lay.resize((OUT,OUT),Image.LANCZOS).save((sys.argv[1] if len(sys.argv)>1 else '.')+'/ps_cdr_print.png',optimize=True)
