use std::sync::{Mutex, OnceLock};

const ROM_CAP: usize = 32 * 1024 * 1024;
const W: usize = 240;
const H: usize = 160;
const FRAME_CYCLES: u64 = 280_896;
const BIOS: &[u8; 0x4000] = include_bytes!("../spec/gba_bios_stub.bin");

struct Gba {
    rom: Box<[u8]>, rom_len: usize,
    ewram: Box<[u8]>, iwram: Box<[u8]>, io: Box<[u8]>,
    palette: Box<[u8]>, vram: Box<[u8]>, oam: Box<[u8]>, sram: Box<[u8]>,
    fb: Box<[u32]>, audio: Box<[i16]>, audio_pairs: usize,
    r: [u32; 16], cpsr: u32, cycles: u64, keys: u16, halted: bool, audio_phase:u32, frame_no:u64,
}

impl Gba {
    fn new() -> Self {
        Self {
            rom: vec![0; ROM_CAP].into_boxed_slice(), rom_len: 0,
            ewram: vec![0; 0x40000].into_boxed_slice(), iwram: vec![0; 0x8000].into_boxed_slice(),
            io: vec![0; 0x400].into_boxed_slice(), palette: vec![0; 0x400].into_boxed_slice(),
            vram: vec![0; 0x18000].into_boxed_slice(), oam: vec![0; 0x400].into_boxed_slice(),
            sram: vec![0xff; 0x10000].into_boxed_slice(), fb: vec![0xff00_0000; W*H].into_boxed_slice(),
            audio: vec![0; 4096].into_boxed_slice(), audio_pairs: 0,
            r: [0; 16], cpsr: 0xd3, cycles: 0, keys: 0, halted:false, audio_phase:0,frame_no:0,
        }
    }
    fn reset(&mut self) {
        self.ewram.fill(0); self.iwram.fill(0); self.io.fill(0); self.palette.fill(0);
        self.vram.fill(0); self.oam.fill(0); self.fb.fill(0xffff_ffff);
        self.r = [0; 16]; self.r[15] = 0; self.cpsr = 0xd3; self.cycles = 0; self.audio_pairs = 0;self.halted=false;self.audio_phase=0;self.frame_no=0;
        self.write16(0x0400_0130, (!self.keys) & 0x03ff);
    }
    fn map_vram(a: u32) -> usize { let mut x=(a as usize)&0x1ffff; if x>=0x18000{x-=0x8000} x }
    fn read8(&self, a:u32)->u8 { match a>>24 {
        0x00 => BIOS.get((a&0x3fff) as usize).copied().unwrap_or(0),
        0x02 => self.ewram[(a as usize)&0x3ffff], 0x03=>self.iwram[(a as usize)&0x7fff],
        0x04=>self.io.get((a as usize)&0x3ff).copied().unwrap_or(0), 0x05=>self.palette[(a as usize)&0x3ff],
        0x06=>self.vram[Self::map_vram(a)], 0x07=>self.oam[(a as usize)&0x3ff],
        0x08..=0x0d=>self.rom.get(((a-0x0800_0000) as usize)%ROM_CAP).copied().unwrap_or(0),
        0x0e=>self.sram[(a as usize)&0xffff], _=>0 }
    }
    fn read16(&self,a:u32)->u16 { u16::from_le_bytes([self.read8(a),self.read8(a+1)]) }
    fn read32(&self,a:u32)->u32 { let b=a&!3; let v=u32::from_le_bytes([self.read8(b),self.read8(b+1),self.read8(b+2),self.read8(b+3)]); v.rotate_right((a&3)*8) }
    fn write8(&mut self,a:u32,v:u8){ match a>>24 {
        0x02=>self.ewram[(a as usize)&0x3ffff]=v, 0x03=>self.iwram[(a as usize)&0x7fff]=v,
        0x04=>{let i=(a as usize)&0x3ff;if i<self.io.len(){self.io[i]=v;if i>=0xbb&&i<=0xdf&&(i-0xbb)%12==0&&v&0x80!=0{let ch=(i-0xbb)/12;self.run_dma(ch)}}},
        0x05=>self.palette[(a as usize)&0x3ff]=v,0x06=>{let i=Self::map_vram(a);self.vram[i]=v},
        0x07=>self.oam[(a as usize)&0x3ff]=v,0x0e=>self.sram[(a as usize)&0xffff]=v,_=>{} }
    }
    fn write16(&mut self,a:u32,v:u16){let b=v.to_le_bytes();self.write8(a&!1,b[0]);self.write8((a&!1)+1,b[1])}
    fn write32(&mut self,a:u32,v:u32){let b=v.to_le_bytes();for i in 0..4{self.write8((a&!3)+i,b[i as usize])}}
    fn run_dma(&mut self,ch:usize){let base=0xb0+ch*12;let ctl=u16::from_le_bytes([self.io[base+10],self.io[base+11]]);if ctl>>12&3!=0{return}let mut src=u32::from_le_bytes(self.io[base..base+4].try_into().unwrap());let mut dst=u32::from_le_bytes(self.io[base+4..base+8].try_into().unwrap());let raw=u16::from_le_bytes([self.io[base+8],self.io[base+9]])as u32;let count=if raw==0{if ch==3{0x10000}else{0x4000}}else{raw};let word=ctl&0x0400!=0;let step=if word{4}else{2};let sm=(ctl>>7)&3;let dm=(ctl>>5)&3;for _ in 0..count{if word{let v=self.read32(src);self.write32(dst,v)}else{let v=self.read16(src);self.write16(dst,v)}src=match sm{0=>src+step,1=>src-step,_=>src};dst=match dm{0|3=>dst+step,1=>dst-step,_=>dst}}self.io[base+11]&=0x7f}
    fn swi(&mut self, n:u8) { match n {
        0x02|0x04|0x05=>self.halted=true,
        0x06|0x07=>{let a=self.r[0]as i32;let b=self.r[1]as i32;if b!=0{self.r[0]=(a/b)as u32;self.r[1]=(a%b)as u32;self.r[3]=(a/b).unsigned_abs()}},
        0x08=>self.r[0]=(self.r[0]as f64).sqrt()as u32,
        0x0b|0x0c=>{let fast=n==0x0c;let ctl=self.r[2];let fill=ctl>>24&1!=0;let words=if fast{(ctl&0x1f_ffff)*8}else{ctl&0x1f_ffff};let word=fast||ctl>>26&1!=0;let step=if word{4}else{2};let mut src=self.r[0];let mut dst=self.r[1];let held=if word{self.read32(src)}else{self.read16(src)as u32};for _ in 0..words{let v=if fill{held}else if word{self.read32(src)}else{self.read16(src)as u32};if word{self.write32(dst,v)}else{self.write16(dst,v as u16)}if !fill{src+=step}dst+=step}self.r[0]=src;self.r[1]=dst},
        _=>{}
    }}
    fn cond(&self,c:u32)->bool {let n=self.cpsr>>31!=0;let z=self.cpsr>>30&1!=0;let carry=self.cpsr>>29&1!=0;let v=self.cpsr>>28&1!=0;match c{0=>z,1=>!z,2=>carry,3=>!carry,4=>n,5=>!n,6=>v,7=>!v,8=>carry&&!z,9=>!carry||z,10=>n==v,11=>n!=v,12=>!z&&n==v,13=>z||n!=v,14=>true,_=>false}}
    fn set_nz(&mut self,v:u32){self.cpsr=(self.cpsr&0x3fff_ffff)|(v&0x8000_0000)|if v==0{1<<30}else{0}}
    fn set_c(&mut self, c: bool) { if c { self.cpsr |= 1<<29 } else { self.cpsr &= !(1<<29) } }
    fn set_add_flags(&mut self, a:u32, b:u32, r:u32) { self.set_nz(r); self.set_c((a as u64+b as u64)>u32::MAX as u64); let v=(!(a^b)&(a^r))>>31!=0; if v{self.cpsr|=1<<28}else{self.cpsr&=!(1<<28)} }
    fn set_sub_flags(&mut self, a:u32, b:u32, r:u32) { self.set_nz(r); self.set_c(a>=b); let v=((a^b)&(a^r))>>31!=0; if v{self.cpsr|=1<<28}else{self.cpsr&=!(1<<28)} }
    fn operand2(&self,op:u32)->u32 { if op>>25&1!=0 {let imm=op&255;imm.rotate_right(((op>>8)&15)*2)} else {let mut v=self.r[(op&15)as usize];let ty=(op>>5)&3;let n=if op>>4&1==0{(op>>7)&31}else{self.r[((op>>8)&15)as usize]&255};if n!=0{v=match ty{0=>v.wrapping_shl(n),1=>v.wrapping_shr(n),2=>((v as i32)>>n.min(31))as u32,_=>v.rotate_right(n&31)}}v} }
    fn step_arm(&mut self,op:u32){let pc=self.r[15];self.r[15]=pc.wrapping_add(8);if !self.cond(op>>28){self.r[15]=pc+4;return}
        if op&0x0fff_fff0==0x012f_ff10 {let x=self.r[(op&15)as usize];self.cpsr=(self.cpsr&!0x20)|((x&1)<<5);self.r[15]=x&!1;return}
        match (op>>25)&7 {
            5=>{let mut d=((op&0x00ff_ffff)<<2)as i32;if d&0x0200_0000!=0{d|=!0x03ff_ffff}if op>>24&1!=0{self.r[14]=pc+4}self.r[15]=(pc.wrapping_add(8) as i32).wrapping_add(d)as u32;}
            4=>{let rn=((op>>16)&15)as usize;let list=op&0xffff;let up=op>>23&1!=0;let pre=op>>24&1!=0;let load=op>>20&1!=0;let mut addr=self.r[rn];for i in 0..16{let bit=if up{i}else{15-i};if list>>bit&1!=0{if pre{addr=if up{addr+4}else{addr-4}}if load{self.r[bit as usize]=self.read32(addr)}else{self.write32(addr,self.r[bit as usize])}if !pre{addr=if up{addr+4}else{addr-4}}}}if op>>21&1!=0{self.r[rn]=addr}}
            2|3=>{let rn=((op>>16)&15)as usize;let rd=((op>>12)&15)as usize;let mut off=if op>>25&1!=0{self.operand2(op&0xfff)}else{op&0xfff};if op>>23&1==0{off=(!off).wrapping_add(1)}let pre=op>>24&1!=0;let addr=if pre{self.r[rn].wrapping_add(off)}else{self.r[rn]};if op>>20&1!=0{self.r[rd]=if op>>22&1!=0{self.read8(addr)as u32}else{self.read32(addr)}}else if op>>22&1!=0{self.write8(addr,self.r[rd]as u8)}else{self.write32(addr,self.r[rd])}if !pre||op>>21&1!=0{self.r[rn]=self.r[rn].wrapping_add(off)}}
            0|1=>{let code=(op>>21)&15;let rn=self.r[((op>>16)&15)as usize];let rd=((op>>12)&15)as usize;let b=self.operand2(op);let (res,carry)=match code{0=>(rn&b,false),1=>(rn^b,false),2=>rn.overflowing_sub(b),4=>rn.overflowing_add(b),10=>rn.overflowing_sub(b),12=>(rn|b,false),13=>(b,false),14=>(rn&!b,false),15=>(!b,false),_=>(rn,false)};if matches!(code,8..=11){self.set_nz(res)}else{self.r[rd]=res;if op>>20&1!=0{self.set_nz(res);if matches!(code,2|4){if carry{self.cpsr|=1<<29}else{self.cpsr&=!(1<<29)}}}}}
            _=>{}
        } if self.r[15]==pc.wrapping_add(8){self.r[15]=pc.wrapping_add(4)}
    }
    fn step_thumb(&mut self, op:u16) {
        let pc=self.r[15]; self.r[15]=pc+4;
        if op&0xe000==0 { // shifts and add/subtract
            let rd=(op&7)as usize; let rs=((op>>3)&7)as usize;
            if op&0x1800!=0x1800 { let kind=(op>>11)&3; let n=((op>>6)&31)as u32; let a=self.r[rs];
                let (r,c)=match kind {0=>if n==0{(a,None)}else{(a<<n,Some(a>>(32-n)&1!=0))},1=>{let n=if n==0{32}else{n};(if n==32{0}else{a>>n},Some(a>>(n-1)&1!=0))},_=>{let n=if n==0{32}else{n};(((a as i32)>>n.min(31))as u32,Some(a>>(n.min(32)-1)&1!=0))}};
                self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}
            } else { let a=self.r[rs];let b=if op&0x0400!=0{((op>>6)&7)as u32}else{self.r[((op>>6)&7)as usize]};let sub=op&0x0200!=0;let r=if sub{a.wrapping_sub(b)}else{a.wrapping_add(b)};self.r[rd]=r;if sub{self.set_sub_flags(a,b,r)}else{self.set_add_flags(a,b,r)} }
        } else if op&0xe000==0x2000 { let rd=((op>>8)&7)as usize;let b=(op&255)as u32;let a=self.r[rd];match(op>>11)&3{0=>{self.r[rd]=b;self.set_nz(b)},1=>{let r=a.wrapping_sub(b);self.set_sub_flags(a,b,r)},2=>{let r=a.wrapping_add(b);self.r[rd]=r;self.set_add_flags(a,b,r)},_=>{let r=a.wrapping_sub(b);self.r[rd]=r;self.set_sub_flags(a,b,r)}}
        } else if op&0xfc00==0x4000 { let rd=(op&7)as usize;let rs=((op>>3)&7)as usize;let a=self.r[rd];let b=self.r[rs];match(op>>6)&15{
            0=>{self.r[rd]=a&b;self.set_nz(self.r[rd])},1=>{self.r[rd]=a^b;self.set_nz(self.r[rd])},
            2=>{let n=b&255;let(r,c)=if n==0{(a,None)}else if n<32{(a<<n,Some(a>>(32-n)&1!=0))}else if n==32{(0,Some(a&1!=0))}else{(0,Some(false))};self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}},
            3=>{let n=b&255;let(r,c)=if n==0{(a,None)}else if n<32{(a>>n,Some(a>>(n-1)&1!=0))}else if n==32{(0,Some(a>>31!=0))}else{(0,Some(false))};self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}},
            4=>{let n=b&255;let(r,c)=if n==0{(a,None)}else if n<32{(((a as i32)>>n)as u32,Some(a>>(n-1)&1!=0))}else{(((a as i32)>>31)as u32,Some(a>>31!=0))};self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}},
            5=>{let c=(self.cpsr>>29)&1;let r=a.wrapping_add(b).wrapping_add(c);self.r[rd]=r;self.set_add_flags(a,b.wrapping_add(c),r)},
            6=>{let borrow=1-((self.cpsr>>29)&1);let bb=b.wrapping_add(borrow);let r=a.wrapping_sub(bb);self.r[rd]=r;self.set_sub_flags(a,bb,r)},
            7=>{let n=b&31;if b&255!=0{let r=a.rotate_right(n);self.r[rd]=r;self.set_nz(r);self.set_c(r>>31!=0)}},
            8=>self.set_nz(a&b),9=>{let r=0u32.wrapping_sub(b);self.r[rd]=r;self.set_sub_flags(0,b,r)},10=>{let r=a.wrapping_sub(b);self.set_sub_flags(a,b,r)},11=>{let r=a.wrapping_add(b);self.set_add_flags(a,b,r)},
            12=>{self.r[rd]=a|b;self.set_nz(self.r[rd])},13=>{self.r[rd]=a.wrapping_mul(b);self.set_nz(self.r[rd])},14=>{self.r[rd]=a&!b;self.set_nz(self.r[rd])},15=>{self.r[rd]=!b;self.set_nz(self.r[rd])},_=>{}}
        } else if op&0xfc00==0x4400 {let rs=((op>>3)&15)as usize;let rd=((op&7)|((op>>4)&8))as usize;match(op>>8)&3{0=>self.r[rd]=self.r[rd].wrapping_add(self.r[rs]),1=>{let r=self.r[rd].wrapping_sub(self.r[rs]);self.set_sub_flags(self.r[rd],self.r[rs],r)},2=>self.r[rd]=self.r[rs],_=>{let x=self.r[rs];self.cpsr=(self.cpsr&!0x20)|((x&1)<<5);self.r[15]=x&!1}}
        } else if op&0xf800==0x4800 {let rd=((op>>8)&7)as usize;self.r[rd]=self.read32(((pc+4)&!3)+((op&255)as u32)*4)
        } else if op&0xf000==0x5000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let ro=((op>>6)&7)as usize;let a=self.r[rb].wrapping_add(self.r[ro]);match(op>>9)&7{0=>self.write32(a,self.r[rd]),1=>self.write16(a,self.r[rd]as u16),2=>self.write8(a,self.r[rd]as u8),3=>self.r[rd]=self.read8(a)as i8 as i32 as u32,4=>self.r[rd]=self.read32(a),5=>self.r[rd]=self.read16(a)as u32,6=>self.r[rd]=self.read8(a)as u32,_=>self.r[rd]=self.read16(a)as i16 as i32 as u32}
        } else if op&0xe000==0x6000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let load=op&0x0800!=0;let byte=op&0x1000!=0;let n=((op>>6)&31)as u32;let a=self.r[rb]+if byte{n}else{n*4};if load{self.r[rd]=if byte{self.read8(a)as u32}else{self.read32(a)}}else if byte{self.write8(a,self.r[rd]as u8)}else{self.write32(a,self.r[rd])}
        } else if op&0xf000==0x8000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let a=self.r[rb]+(((op>>6)&31)as u32)*2;if op&0x0800!=0{self.r[rd]=self.read16(a)as u32}else{self.write16(a,self.r[rd]as u16)}
        } else if op&0xf000==0x9000 {let rd=((op>>8)&7)as usize;let a=self.r[13]+((op&255)as u32)*4;if op&0x0800!=0{self.r[rd]=self.read32(a)}else{self.write32(a,self.r[rd])}
        } else if op&0xf000==0xa000 {let rd=((op>>8)&7)as usize;self.r[rd]=if op&0x0800!=0{self.r[13]}else{(pc+4)&!3}+((op&255)as u32)*4
        } else if op&0xf600==0xb400 {let pop=op&0x0800!=0;let extra=op&0x0100!=0;let list=op&255;if pop{for i in 0..8{if list>>i&1!=0{self.r[i]=self.read32(self.r[13]);self.r[13]+=4}}if extra{self.r[15]=self.read32(self.r[13])&!1;self.r[13]+=4}}else{if extra{self.r[13]-=4;self.write32(self.r[13],self.r[14])}for i in(0..8).rev(){if list>>i&1!=0{self.r[13]-=4;self.write32(self.r[13],self.r[i])}}}
        } else if op&0xff00==0xb000 {let d=((op&127)as u32)*4;if op&0x80!=0{self.r[13]-=d}else{self.r[13]+=d}
        } else if op&0xf000==0xc000 {let rb=((op>>8)&7)as usize;let mut a=self.r[rb];for i in 0..8{if op>>i&1!=0{if op&0x0800!=0{self.r[i]=self.read32(a)}else{self.write32(a,self.r[i])}a+=4}}self.r[rb]=a
        } else if op&0xf000==0xd000 {let c=((op>>8)&15)as u32;if c==15{self.swi((op&255)as u8)}else if c<14&&self.cond(c){self.r[15]=(pc+4).wrapping_add(((op as i8 as i32)*2)as u32)}
        } else if op&0xf800==0xe000 {let d=(((op&0x7ff)as i16)<<5>>4)as i32;self.r[15]=(pc+4).wrapping_add(d as u32)
        } else if op&0xf800==0xf000 {self.r[14]=(pc+4).wrapping_add(((((op&0x7ff)as i16)<<5>>5)as i32 as u32)<<12)
        } else if op&0xf800==0xf800 {let t=self.r[14].wrapping_add(((op&0x7ff)as u32)*2);self.r[14]=(pc+2)|1;self.r[15]=t}
        if self.r[15]==pc+4{self.r[15]=pc+2}
    }
    fn step(&mut self){let pc=self.r[15];if self.cpsr&0x20!=0{let op=self.read16(pc);self.step_thumb(op);self.cycles+=1}else{let op=self.read32(pc);self.step_arm(op);self.cycles+=1}}
    fn vblank_callback(&mut self){if self.read16(0x0400_0200)&1==0||self.read16(0x0400_0208)&1==0||self.read16(0x0400_0004)&8==0{return}let mut cb=0;for a in(0x0300_0000..0x0300_7ff8).step_by(4){let p=self.read32(a);if self.read32(a+4)==1&&p&1!=0&&matches!(p>>24,0x02|0x03|0x08..=0x0d){cb=p;break}}if cb==0{return}let saved=self.r;let saved_cpsr=self.cpsr;self.r[14]=0x0f00_0001;self.r[15]=cb&!1;self.cpsr=(self.cpsr&!0x20)|((cb&1)<<5);for _ in 0..100_000{if self.r[15]==0x0f00_0000{break}self.step()}self.r=saved;self.cpsr=saved_cpsr;}
    fn text_bg_pixel(&self,bg:usize,x:usize,y:usize)->Option<(u16,u16)>{let cnt=self.read16(0x0400_0008+(bg as u32)*2);let sx=(x+self.read16(0x0400_0010+(bg as u32)*4)as usize)&511;let sy=(y+self.read16(0x0400_0012+(bg as u32)*4)as usize)&511;let size=(cnt>>14)&3;let(w,h)=match size{0=>(256,256),1=>(512,256),2=>(256,512),_=>(512,512)};let px=sx%w;let py=sy%h;let block=(px/256)+(py/256)*(w/256);let map=(0x0600_0000+(((cnt>>8)&31)as u32)*0x800+(block as u32)*0x800)+((((py&255)/8)*32+(px&255)/8)as u32)*2;let e=self.read16(map);let mut tx=px&7;let mut ty=py&7;if e&0x400!=0{tx=7-tx}if e&0x800!=0{ty=7-ty}let tile=(e&0x3ff)as u32;let chr=0x0600_0000+(((cnt>>2)&3)as u32)*0x4000;if cnt&0x80!=0{let ix=self.read8(chr+tile*64+(ty*8+tx)as u32)as u16;if ix==0{None}else{Some((self.read16(0x0500_0000+(ix as u32)*2),cnt&3))}}else{let b=self.read8(chr+tile*32+(ty*4+tx/2)as u32);let ix=if tx&1==0{b&15}else{b>>4};if ix==0{None}else{let pal=(e>>12)as u32;Some((self.read16(0x0500_0000+(pal*16+ix as u32)*2),cnt&3))}}}
    fn obj_pixel(&self,x:usize,y:usize,dc:u16)->Option<(u16,u16)>{let mut best:Option<(u16,u16,usize)>=None;let dims=[[(8,8),(16,16),(32,32),(64,64)],[(16,8),(32,8),(32,16),(64,32)],[(8,16),(8,32),(16,32),(32,64)]];for n in 0..128{let o=n*8;let a0=u16::from_le_bytes([self.oam[o],self.oam[o+1]]);let a1=u16::from_le_bytes([self.oam[o+2],self.oam[o+3]]);let a2=u16::from_le_bytes([self.oam[o+4],self.oam[o+5]]);if a0&0x0300==0x0200||a0&0x0c00==0x0800{continue}let shape=((a0>>14)&3)as usize;if shape==3{continue}let size=((a1>>14)&3)as usize;let(w,h)=dims[shape][size];let ox=(a1&0x1ff)as i32;let oy=(a0&0xff)as i32;let mut px=x as i32-ox;if px< -256{px+=512}let mut py=y as i32-oy;if py< -128{py+=256}if px<0||py<0||px>=w||py>=h{continue}if a0&0x0100==0{if a1&0x1000!=0{px=w-1-px}if a1&0x2000!=0{py=h-1-py}}else{continue}let color256=a0&0x2000!=0;let base=(a2&0x3ff)as u32&if color256{!1}else{!0};let stride=if dc&0x40!=0{(w/8)as u32*if color256{2}else{1}}else{32};let tile=base+(py as u32/8)*stride+(px as u32/8)*if color256{2}else{1};let addr=0x0601_0000+tile*32+(py as u32&7)*if color256{8}else{4}+(px as u32&7)/if color256{1}else{2};let b=self.read8(addr);let ix=if color256{b}else if px&1==0{b&15}else{b>>4};if ix==0{continue}let pi=if color256{ix as u32}else{((a2>>12)as u32)*16+ix as u32};let c=self.read16(0x0500_0200+pi*2);let p=(a2>>10)&3;if best.map_or(true,|q|(p,n)<(q.1,q.2)){best=Some((c,p,n))}}best.map(|q|(q.0,q.1))}
    fn rgba(c:u16)->u32{fn cv(v:u16)->u32{(v as u32*8).saturating_sub(8).min(239)}let r=cv(c&31);let g=cv((c>>5)&31);let b=cv((c>>10)&31);0xff00_0000|(b<<16)|(g<<8)|r}
    fn render(&mut self){let dc=self.read16(0x0400_0000);let mode=dc&7;if dc&0x80!=0{self.fb.fill(0xffff_ffff);return}for y in 0..H{for x in 0..W{let(mut c,bgp)=match mode{0=>{let mut best=(self.read16(0x0500_0000),4u16,4usize);for bg in 0..4{if dc>>(8+bg)&1!=0{if let Some((c,p))=self.text_bg_pixel(bg,x,y){if(p,bg)<(best.1,best.2){best=(c,p,bg)}}}}(best.0,best.1)},3=>(self.read16(0x0600_0000+((y*W+x)*2)as u32),4),4=>{let page=if dc&0x10!=0{0xa000}else{0};let ix=self.read8(0x0600_0000+page+(y*W+x)as u32)as u32;(self.read16(0x0500_0000+ix*2),4)},5 if x<160&&y<128=>{let page=if dc&0x10!=0{0xa000}else{0};(self.read16(0x0600_0000+page+((y*160+x)*2)as u32),4)},_=>(self.read16(0x0500_0000),4)};if dc&0x1000!=0{if let Some((oc,op))=self.obj_pixel(x,y,dc){if op<=bgp{c=oc}}}self.fb[y*W+x]=Self::rgba(c)}}}
    fn run_frame(&mut self){let target=self.cycles+FRAME_CYCLES;if self.frame_no>0{self.vblank_callback()}self.halted=false;while self.cycles<target&&!self.halted{self.step()}self.cycles=target;self.render();if self.frame_no==0{self.fb.fill(0xffff_ffff)}else if self.frame_no<3{self.fb.fill(0xff00_0000)}self.frame_no+=1;self.audio_phase+=32768;let n=(self.audio_phase/60)as usize;self.audio_phase%=60;self.audio[..n*2].fill(0);self.audio_pairs=n;}
}

static EMU: OnceLock<Mutex<Gba>> = OnceLock::new();
fn emu()->&'static Mutex<Gba>{EMU.get_or_init(||Mutex::new(Gba::new()))}

#[no_mangle] pub extern "C" fn emu_init()->i32{let _=emu();1}
#[no_mangle] pub extern "C" fn emu_rom_buffer()->*mut u8{emu().lock().unwrap().rom.as_mut_ptr()}
#[no_mangle] pub extern "C" fn emu_load_rom(len:i32)->i32{if len<0||len as usize>ROM_CAP{return 0}let mut e=emu().lock().unwrap();e.rom_len=len as usize;e.reset();1}
#[no_mangle] pub extern "C" fn emu_reset()->i32{emu().lock().unwrap().reset();1}
#[no_mangle] pub extern "C" fn emu_set_keys(k:u32){let mut e=emu().lock().unwrap();e.keys=(k as u16)&0x3ff;let v=!e.keys&0x3ff;e.write16(0x0400_0130,v)}
#[no_mangle] pub extern "C" fn emu_run_frame(){emu().lock().unwrap().run_frame()}
#[no_mangle] pub extern "C" fn emu_framebuffer()->*mut u32{emu().lock().unwrap().fb.as_mut_ptr()}
#[no_mangle] pub extern "C" fn emu_audio_buffer()->*mut i16{emu().lock().unwrap().audio.as_mut_ptr()}
#[no_mangle] pub extern "C" fn emu_audio_samples()->i32{let mut e=emu().lock().unwrap();let n=e.audio_pairs;e.audio_pairs=0;n as i32}
#[no_mangle] pub extern "C" fn emu_audio_rate()->i32{32768}
#[no_mangle] pub extern "C" fn emu_debug_pc()->u32{emu().lock().unwrap().r[15]}
#[no_mangle] pub extern "C" fn emu_debug_io(off:u32)->u32{emu().lock().unwrap().read32(0x0400_0000+(off&0x3fc))}
#[no_mangle] pub extern "C" fn emu_debug_reg(n:u32)->u32{emu().lock().unwrap().r[(n&15)as usize]}
#[no_mangle] pub extern "C" fn emu_debug_step(){emu().lock().unwrap().step()}
#[no_mangle] pub extern "C" fn emu_debug_read(a:u32)->u32{emu().lock().unwrap().read32(a)}
