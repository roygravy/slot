# PlayStation band: body and lid atlases (24 lid angles). Run: python3 tools/carts/ps_slot.py assets
# Derived from the approved previews (band4.py + full.py): one camera over the whole console, the band is its top 58 rows,
# the 90 rows above hold the raised lid.
# PS band built like tv_slots.py builds the NES/SNES bands: the same housing texture, rim and
# lighting, retinted to the PS1 grey; the middle block treated as the NES lid (lid_seams).
import math, numpy as np
from PIL import Image, ImageDraw, ImageFilter
from PIL import Image, ImageDraw, ImageChops, ImageFilter
import os
AS=os.environ.get('PS_ASSETS','assets/')+'/'
TINT=[float(v) for v in os.environ.get('PS_TINT','186,186,188').split(',')]
SUFFIX=os.environ.get('PS_SUFFIX','')
OFF=float(os.environ.get('PS_OFF','0'))   # PS_TINT=0,0,0 PS_HL=1 PS_OFF=128: the highlight layer
HL=float(os.environ.get('PS_HL','0'))   # 0..1: light the rims/edges in absolute terms on dark plastic
W,H=720,58
back=np.asarray(Image.open(AS+'slot_back_nes_orig.png').convert('RGBA'),np.float32)
tile=back[:,494:716,:3]                      # the right housing's plain plastic (grain, rim, light)
house=np.concatenate([tile,tile[:,::-1]]*3,1)[:,:W]
grey_house=house.copy()
house=house*np.array([TINT[0]/188,TINT[1]/186,TINT[2]/180])
if HL>0:   # keep the grain and the lit rim readable: add the grey housing's own light/dark structure back in absolute terms
    med=np.median(grey_house.reshape(-1,3),0)
    house=house+HL*0.55*(grey_house-med)+HL*np.array([10.,10.,12.])   # PS1 grey, a shade cooler than the NES
k=W/888.0
PSS=float(os.environ.get('PS_S','1'))
lx,rx=round((258-28)*k),round((683-28)*k)    # middle block between the wings (photo)
_c=(lx+rx)/2; lx,rx=round(_c-(_c-lx)*PSS),round(_c+(rx-_c)*PSS)
NH=round(float(os.environ.get('PS_NH_MM','4'))*W/270)   # middle block 4 mm lower (Roy)
WING=float(os.environ.get('PS_WING_MM','2.5'))          # round side edges on the wings, mm (Roy 3-dec: A, 2.5)
WING_SH=float(os.environ.get('PS_WING_SH','0.3'))       # the left wing's shadow on the lowered middle block
R_CORNER=4.0
def corner(a,col0,row0,step,r=R_CORNER):
    for j in range(int(r)+1):
        for i in range(int(r)+1):
            dx,dy=max(r-(i+.5),0),max(r-(j+.5),0)
            a[row0+j,col0+step*i]*=np.clip(r-math.hypot(dx,dy)+.5,0,1)
W=720; DEPTH=round(W*625/910)          # console depth from the full photo (910 x 625)
TOP=90; BOT=0; BUTTONS=False                                 # room above the front edge for the lid when it comes up
S=2
MM=W/270
NH=round(4*MM)
R=274*k*PSS; CX=W/2; CY=37*k+R; YH=CY+R    # lid, hinge at its back edge
DC=2500.0; YV=YH+1000.0               # camera seen from the front, as the shelf is: the lid comes up toward it
LIGHT=(0.35,0.22)
P=np.array([187,181,149,137,126,106,87,69,39,49,37,70,97,123,143,154,161,169,170],np.float32)/174.0
plastic=house[30,lx-6]
def tex(h):
    plain=house[14:];rows=np.concatenate([plain,plain[::-1]],0)
    t=np.concatenate([house[:14]]+[rows]*(h//rows.shape[0]+2),0)[:h]   # the rim only at the top
    return t
def body_closed():
    H=DEPTH
    t=tex(H).copy()
    mid=np.zeros_like(t);mid[NH:]=t[:H-NH]
    t[:,lx:rx]=mid[:,lx:rx]
    a=np.ones((H,W));a[:NH,lx:rx]=0
    gap=plastic*0.42
    t[:,lx:lx+2]=gap;t[:,rx-2:rx]=gap
    t[NH:,lx+2]=np.minimum(255,t[NH:,lx+2]*1.08+6);t[NH:,rx-4:rx-2]=np.minimum(255,t[NH:,rx-4:rx-2]*1.05+4);t[:,rx]*=0.8
    def corner(col0,row0,step,r=4.0):
        for j in range(int(r)+1):
            for i in range(int(r)+1):
                dx,dy=max(r-(i+.5),0),max(r-(j+.5),0)
                a[row0+j,col0+step*i]*=np.clip(r-math.hypot(dx,dy)+.5,0,1)
    if WING>0:   # the wings stand higher: their side edges round off, lit from the top left
        F=WING*MM
        xx=np.arange(W,dtype=np.float32)+.5
        for x0,x1 in ((0,lx),(rx,W)):
            dl=xx-x0; dr=x1-xx
            for dist,lit in ((dl,0.45),(dr,-0.45)):
                u=np.clip(dist/F,0,1); slope=np.sqrt(np.clip(1-u**2,0,1))
                k=np.where((xx>=x0)&(xx<x1),1+slope*(0.30*lit/0.45*0.6-0.10),1)
                t*=k[None,:,None]
        if WING_SH>0:   # the left wing throws a soft shadow onto the lowered middle block
            d=np.arange(W,dtype=np.float32)-lx
            sh=np.where(d>=0,np.exp(-d/(1.5*MM)),0)*WING_SH
            t[NH:,:]*=(1-sh)[None,:,None]
    rc=max(4.0,WING*MM) if WING>0 else 4.0
    corner(lx-1,0,-1,rc);corner(rx,0,1,rc);corner(0,0,1,rc);corner(W-1,0,-1,rc)
    # the step above the lowered middle block and the outer corners show the shelf, not grey
    yy,xx=np.mgrid[0:H,0:W];inl=np.hypot(xx+.5-CX,yy+.5-CY)<=R+1
    pl=tex(H)[:,:,:]*0.96;sh=np.zeros_like(pl);sh[NH:]=pl[:H-NH]
    t=np.where(inl[...,None],sh,t)
    a2=a                                                   # outer corners of the console
    img=Image.fromarray(np.dstack([(t+OFF).clip(0,255),a2*255]).astype(np.uint8),'RGBA')
    big=img.resize((W*S,H*S),Image.LANCZOS)
    # OPEN, POWER and RESET buttons (photo positions), outlined like the lid
    dr=ImageDraw.Draw(big)
    f=720/910
    for x,y,dd in ([] if not BUTTONS else (((322-195)*f,(228-128)*f,125*f),((975-195)*f,(228-128)*f,125*f),((1003-195)*f,(360-128)*f,60*f))):
        r=dd/2
        dr.ellipse(((x-r)*S,(y-r)*S,(x+r)*S,(y+r)*S),outline=(72,72,74,255),width=int(1.5*S))
        dr.ellipse(((x-r+1.5)*S,(y-r+1.5)*S,(x+r-1.5)*S,(y+r-1.5)*S),outline=(238,238,240,140),width=S)
    return big
SH_OFF=(2.0,3.0)   # the lid lies ON the body, 5 mm high: light from the top left throws its shadow down right
def raised(arr):
    """Lid ON the body, 5 mm high with a 3 mm round edge, lit from above like the other bands:
    the rounded edge turns bright where it faces the light and dark where it turns away; the
    body gets a dark foot all round and a cast shadow down right. Returns (closed, face, dist)."""
    yy,xx=np.mgrid[0:arr.shape[0],0:arr.shape[1]].astype(np.float32)
    X=(xx+.5)/S;Y=(yy+.5)/S
    d=np.hypot(X-CX,Y-CY)
    inside=np.clip((R-d)*S+.5,0,1)
    face=arr.copy()
    nx,ny=(X-CX)/np.maximum(d,1e-3),(Y-CY)/np.maximum(d,1e-3)
    Lx,Ly=-0.45,-0.89                         # light from the top, a little left
    lit=nx*Lx+ny*Ly                          # +1 facing the light
    F=3*MM                                    # the round edge
    u=np.clip((R-d)/F,0,1)                   # 0 at the outline, 1 where the flat top starts
    slope=np.sqrt(np.clip(1-u**2,0,1))       # quarter round: steep at the outline, flat inside
    shade=1+slope*(0.30*lit-0.10)
    face[...,:3]*=(shade*1.03)[...,None]
    if HL>0:   # a lit round edge and a soft sheen across the flat top
        edge=(1-u)*np.clip(lit,0,1)
        face[...,:3]+=(HL*(90*edge**1.5+16*np.clip(lit,-0.3,1)*u+8))[...,None]*np.array([1,1,1.05])
    face[...,3]=inside*255
    m=Image.fromarray((inside*255).astype(np.uint8),'L')
    sh=Image.new('L',m.size,0);sh.paste(m,(int(3*S),int(5*S)))
    sh=np.asarray(sh.filter(ImageFilter.GaussianBlur(4*S)),np.float32)/255
    foot=np.exp(-np.clip(d-R,0,None)/1.2)*(d>R)
    closed=arr.copy()
    # the groove round the lid: a dark ring 2 px wide in the body, soft on its outer edge
    groove=np.clip((R+2-d)*S+.5,0,1)*(1-inside)
    closed[...,:3]*=(1-0.45*sh*(1-inside)-0.35*foot)[...,None]
    closed[...,:3]=closed[...,:3]*(1-groove[...,None])+closed[...,:3]*0.42*groove[...,None]
    al=inside[...,None]
    closed[...,:3]=closed[...,:3]*(1-al)+face[...,:3]*al
    return closed,face,d
BASE=None
def scene(deg,cd=None,layer='all'):
    """Console + lid at `deg` (0 shut), as RGBA W x (TOP+DEPTH), front edge at y=TOP."""
    global BASE
    if BASE is None:
        b=np.asarray(body_closed(),np.float32).copy();b[...,:3]-=OFF*(b[...,3:4]>0);cl,fc,d=raised(b);BASE=(b,cl,fc,d)
    b,cl,face,d=BASE
    out=(cl if deg<=0 else b).copy()
    th=math.radians(deg);c,s=math.cos(th),math.sin(th)
    H=DEPTH*S
    if deg>0:
        yy,xx=np.mgrid[0:H,0:W*S].astype(np.float32);X0=(xx+.5)/S;Y0=(yy+.5)/S
        hole=d<=R
        # inside: the grey well, darker under its front rim, the black pickup board, the spindle
        tone=plastic*(0.50+0.22*np.clip((R-d)/30,0,1))[...,None]
        rim=np.clip(1-(Y0-(CY-R))/40,0,1)*0.22
        tone=tone*(1-rim[...,None])
        out[...,:3]=np.where(hole[...,None],tone,out[...,:3])
        bd=Image.new('L',(W*S,H),0);dr=ImageDraw.Draw(bd)
        bx,by=CX-0.11*W,CY-0.05*W
        poly=[(bx-.09*W,by-.10*W),(bx+.08*W,by-.12*W),(bx+.12*W,by-.03*W),(bx+.10*W,by+.10*W),(bx-.03*W,by+.13*W),(bx-.10*W,by+.05*W)]
        dr.polygon([(x*S,y*S) for x,y in poly],fill=255)
        bm=np.asarray(bd.filter(ImageFilter.GaussianBlur(S*.6)),np.float32)/255
        out[...,:3]=out[...,:3]*(1-bm[...,None])+np.array([24,24,26])*bm[...,None]
        sp=np.hypot(X0-CX,Y0-CY)
        out[...,:3]=np.where((sp<9)[...,None],plastic*0.85,out[...,:3]);out[...,:3]=np.where(((sp>=9)&(sp<10.5))[...,None],plastic*0.4,out[...,:3])
        # the lid's shadow (light from the top left)
        a,bb=LIGHT;den=c-bb*s
        if abs(den)>1e-3:
            l=(YH-Y0)/den;X=X0-a*l*s;sy=YH-l
            ins=(l>=0)&(np.hypot(X-CX,sy-CY)<=R)
            m=np.asarray(Image.fromarray((ins*255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(S*(2+3*s))),np.float32)/255
            out[...,:3]*=(1-m*0.32*min(1,deg/8))[...,None]   # softer than the preview (fine-tuned in the build)
    canvas=np.zeros((TOP*S+H+BOT*S,W*S,4),np.float32);canvas[TOP*S:TOP*S+H]=out
    if cd is not None:                       # (rgba array at S, x, y of its centre in console px)
        img,cxp,cyp=cd
        h,w=img.shape[:2];x0=int(cxp*S-w/2);y0=int((cyp+TOP)*S-h/2)
        ys,ye=max(0,y0),min(canvas.shape[0],y0+h);xs,xe=max(0,x0),min(canvas.shape[1],x0+w)
        if ye>ys and xe>xs:
            part=img[ys-y0:ye-y0,xs-x0:xe-x0];al=part[...,3:4]/255
            canvas[ys:ye,xs:xe,:3]=canvas[ys:ye,xs:xe,:3]*(1-al)+part[...,:3]*al
            canvas[ys:ye,xs:xe,3:4]=np.maximum(canvas[ys:ye,xs:xe,3:4],part[...,3:4])
    if layer=='body': deg_lid=0
    else: deg_lid=deg
    if layer=='lid': canvas=np.zeros_like(canvas)
    if deg_lid>0:
        oy,ox=np.mgrid[0:TOP*S+H+BOT*S,0:W*S].astype(np.float32)
        Yp=(oy+.5)/S-TOP;Xp=(ox+.5)/S
        T=5*MM                                   # the lid is 5 mm thick (Roy)
        def project(h):
            """lid layer at height h above its hinge plane: Y = YH - l c + h s, Z = l s + h c"""
            den=c*DC-(Yp-YV)*s
            dd=np.where(np.abs(den)>1e-3,den,1e-3)
            l=((YH+h*s-YV)*DC-(Yp-YV)*(DC-h*c))/dd
            Z=l*s+h*c
            X=CX+(Xp-CX)*(DC-Z)/DC;sy=YH-l
            ok=(l>=0)&(np.hypot(X-CX,sy-CY)<=R)&(DC-Z>1)
            return X,sy,ok
        # the slab's bottom first: where it shows past the top face, that is the 5 mm edge
        Xb,syb,okb=project(0.0)
        edge=plastic*(0.55+0.15*c)+HL*34       # the slab's side catches light on dark plastic
        canvas[okb]=np.concatenate([edge,[255]])
        X,sy,ok=project(T)
        sx=np.clip(X*S,0,W*S-1.001);syy=np.clip(sy*S,0,H-1.001)
        x0=sx.astype(int);y0=syy.astype(int);ax=(sx-x0)[...,None];ay=(syy-y0)[...,None]
        smp=face[y0,x0]*(1-ax)*(1-ay)+face[y0,x0+1]*ax*(1-ay)+face[y0+1,x0]*(1-ax)*ay+face[y0+1,x0+1]*ax*ay
        smp[~ok]=0
        if c<0:   # past upright: its underside, darker, with the hub ring (photo)
            u=np.hypot(X-CX,sy-CY)
            smp[...,:3]=plastic*0.78
            smp[...,:3]=np.where(((u>22)&(u<26))[...,None],plastic*0.55,smp[...,:3])
            smp[...,:3]=np.where((u<=22)[...,None],plastic*0.88,smp[...,:3])
        else:
            smp[...,:3]*=1+0.07*math.sin(2*th)-0.25*(1-c)
        al=(smp[...,3:4]/255)*ok[...,None]
        canvas=canvas*(1-al)+np.concatenate([smp[...,:3],np.full_like(al,255)],-1)*al
    if layer=='lid':
        a=np.maximum(canvas[...,3:4],1e-3)
        canvas=np.concatenate([canvas[...,:3]/np.where(canvas[...,3:4]>0,a/255,1),canvas[...,3:4]],-1)
    if OFF: canvas[...,:3]+=OFF*(canvas[...,3:4]>0)   # the signed highlight layer, stored around OFF
    return Image.fromarray(canvas.clip(0,255).astype(np.uint8),'RGBA').resize((W,TOP+DEPTH+BOT),Image.LANCZOS)

# ---- atlases: 24 lid angles, 4 columns x 6 rows of 720 x ROWS ----
import sys
ROWS=TOP+58
FR=14; STEP=5.5      # past about 70 degrees the lid is below the screen: the last frame holds
cols,rws=4,4
out_dir=sys.argv[1] if len(sys.argv)>1 else '.'
for layer,name in (('body','ps_band_body'),('lid','ps_band_lid')):
    at=Image.new('RGBA',(W*cols,ROWS*rws),(0,0,0,0))
    for i in range(FR):
        deg=i*STEP
        im=scene(deg,None,layer if i>0 or layer=='body' else 'lid').crop((0,0,W,ROWS))
        if layer=='lid' and i==0: im=Image.new('RGBA',(W,ROWS),(0,0,0,0))
        at.paste(im,((i%cols)*W,(i//cols)*ROWS))
    at.save(f'{out_dir}/{name}{SUFFIX}.png',optimize=True)
print('ok')
