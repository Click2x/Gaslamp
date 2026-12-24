# SPDX-License-Identifier: GPL-3.0-or-later
"""Fine detail of saved pictures, against their own brightness: a darker picture does not count as a blurrier one.
sharp.py FOLDER... ; each folder is TOUR/1-stop"""
import sys,glob,os
import numpy as np
from PIL import Image
def blur(a,r):
    for ax in (0,1):
        c=np.cumsum(np.concatenate([np.zeros_like(a.take([0],ax)),a],ax),ax)
        n=a.shape[ax]; i=np.arange(n); lo=np.clip(i-r,0,n); hi=np.clip(i+r+1,0,n)
        a=(c.take(hi,ax)-c.take(lo,ax))/(hi-lo).reshape((-1,1) if ax==0 else (1,-1))
    return a
def one(f):
    im=Image.open(f).convert('L')
    if im.size[1]!=2160: im=im.resize((im.size[0]*2160//im.size[1],2160),Image.BICUBIC)
    a=np.asarray(im,dtype=np.float32); h,w=a.shape
    a=a[h//4:h*9//10, w//10:w*9//10]
    m=blur(a,20); fine=np.abs(a-blur(a,2)); mid=np.abs(blur(a,2)-blur(a,10))
    ok=m>12
    return a.mean(),(fine/m)[ok].mean()*100,(mid/m)[ok].mean()*100
for d in sys.argv[1:]:
    r=[one(f) for f in sorted(glob.glob(d+'/pictures/*.png'))]
    if r: print(f'{d:32} bright {np.mean([x[0] for x in r]):5.1f}  fine/bright %: '+' '.join(f'{x[1]:.2f}' for x in r)+f'  mean {np.mean([x[1] for x in r]):.2f}  mid {np.mean([x[2] for x in r]):.2f}')
