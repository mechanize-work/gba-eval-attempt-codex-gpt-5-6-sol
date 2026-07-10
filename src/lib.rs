use std::sync::{Mutex, OnceLock};
use std::collections::VecDeque;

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
    r: [u32; 16], cpsr: u32, cycles: u64, keys: u16, halted: bool, audio_phase:u64, frame_no:u64,irq_cb:u32,irq_steps:u32,irq_pc:u32,fifo_a:VecDeque<i8>,fifo_b:VecDeque<i8>,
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
            r: [0; 16], cpsr: 0xd3, cycles: 0, keys: 0, halted:false, audio_phase:0,frame_no:0,irq_cb:0,irq_steps:0,irq_pc:0,fifo_a:VecDeque::with_capacity(64),fifo_b:VecDeque::with_capacity(64),
        }
    }
    fn reset(&mut self) {
        self.ewram.fill(0); self.iwram.fill(0); self.io.fill(0); self.palette.fill(0);
        self.vram.fill(0); self.oam.fill(0); self.fb.fill(0xffff_ffff);
        self.r = [0; 16]; self.r[15] = 0; self.cpsr = 0xd3; self.cycles = 0; self.audio_pairs = 0;self.halted=false;self.audio_phase=0;self.frame_no=0;self.irq_cb=0;self.irq_steps=0;self.irq_pc=0;self.fifo_a.clear();self.fifo_b.clear();
        self.write16(0x0400_0130, (!self.keys) & 0x03ff);
    }
    fn map_vram(a: u32) -> usize { let mut x=(a as usize)&0x1ffff; if x>=0x18000{x-=0x8000} x }
    fn read8(&self, a:u32)->u8 { match a>>24 {
        0x00 => BIOS.get((a&0x3fff) as usize).copied().unwrap_or(0),
        0x02 => self.ewram[(a as usize)&0x3ffff], 0x03=>self.iwram[(a as usize)&0x7fff],
        0x04=>{let i=(a as usize)&0x3ff;let line=((self.cycles%FRAME_CYCLES)/1232)as u8;match i{6=>line,7=>0,4=>{let dot=(self.cycles%1232)as u16;let cmp=self.io[5];(self.io[4]&0xf8)|if line>=160{1}else{0}|if dot>=960{2}else{0}|if line==cmp{4}else{0}},_=>self.io.get(i).copied().unwrap_or(0)}}, 0x05=>self.palette[(a as usize)&0x3ff],
        0x06=>self.vram[Self::map_vram(a)], 0x07=>self.oam[(a as usize)&0x3ff],
        0x08..=0x0d=>self.rom.get(((a-0x0800_0000) as usize)%ROM_CAP).copied().unwrap_or(0),
        0x0e=>self.sram[(a as usize)&0xffff], _=>0 }
    }
    fn read16(&self,a:u32)->u16 { u16::from_le_bytes([self.read8(a),self.read8(a+1)]) }
    fn read32(&self,a:u32)->u32 { let b=a&!3; let v=u32::from_le_bytes([self.read8(b),self.read8(b+1),self.read8(b+2),self.read8(b+3)]); v.rotate_right((a&3)*8) }
    fn write8(&mut self,a:u32,v:u8){ match a>>24 {
        0x02=>self.ewram[(a as usize)&0x3ffff]=v, 0x03=>self.iwram[(a as usize)&0x7fff]=v,
        0x04=>{let i=(a as usize)&0x3ff;if i<self.io.len(){self.io[i]=v;if(0xa0..=0xa3).contains(&i){self.fifo_a.push_back(v as i8)}else if(0xa4..=0xa7).contains(&i){self.fifo_b.push_back(v as i8)}if i>=0xbb&&i<=0xdf&&(i-0xbb)%12==0&&v&0x80!=0{let ch=(i-0xbb)/12;self.run_dma(ch,0)}}},
        0x05=>self.palette[(a as usize)&0x3ff]=v,0x06=>{let i=Self::map_vram(a);self.vram[i]=v},
        0x07=>self.oam[(a as usize)&0x3ff]=v,0x0e=>self.sram[(a as usize)&0xffff]=v,_=>{} }
    }
    fn write16(&mut self,a:u32,v:u16){let b=v.to_le_bytes();self.write8(a&!1,b[0]);self.write8((a&!1)+1,b[1])}
    fn write32(&mut self,a:u32,v:u32){let b=v.to_le_bytes();for i in 0..4{self.write8((a&!3)+i,b[i as usize])}}
    fn run_dma(&mut self,ch:usize,timing:u16){let base=0xb0+ch*12;let ctl=u16::from_le_bytes([self.io[base+10],self.io[base+11]]);if ctl>>12&3!=timing||ctl&0x8000==0{return}let mut src=u32::from_le_bytes(self.io[base..base+4].try_into().unwrap());let orig_dst=u32::from_le_bytes(self.io[base+4..base+8].try_into().unwrap());let mut dst=orig_dst;let raw=u16::from_le_bytes([self.io[base+8],self.io[base+9]])as u32;let count=if timing==3{4}else if raw==0{if ch==3{0x10000}else{0x4000}}else{raw};let word=timing==3||ctl&0x0400!=0;let step=if word{4}else{2};let sm=(ctl>>7)&3;let dm=if timing==3{2}else{(ctl>>5)&3};for _ in 0..count{if word{let v=self.read32(src);self.write32(dst,v)}else{let v=self.read16(src);self.write16(dst,v)}src=match sm{0=>src+step,1=>src-step,_=>src};dst=match dm{0|3=>dst+step,1=>dst-step,_=>dst}}self.io[base..base+4].copy_from_slice(&src.to_le_bytes());let final_dst=if dm==3{orig_dst}else{dst};self.io[base+4..base+8].copy_from_slice(&final_dst.to_le_bytes());if timing==0||ctl&0x0200==0{self.io[base+11]&=0x7f}}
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
        if op&0x0f00_0000==0x0f00_0000{self.swi((op&255)as u8);self.r[15]=pc+4;return}
        if op&0x0fbf_0fff==0x010f_0000{let rd=((op>>12)&15)as usize;self.r[rd]=self.cpsr;self.r[15]=pc+4;return}
        if op&0x0fb0_fff0==0x0120_f000||op&0x0fb0_f000==0x0320_f000{let v=if op>>25&1!=0{let x=op&255;x.rotate_right(((op>>8)&15)*2)}else{self.r[(op&15)as usize]};let fields=(op>>16)&15;let mut mask=0;if fields&1!=0{mask|=0xff}if fields&2!=0{mask|=0xff00}if fields&4!=0{mask|=0xff0000}if fields&8!=0{mask|=0xff000000}self.cpsr=(self.cpsr&!mask)|(v&mask);self.r[15]=pc+4;return}
        if op&0x0f80_00f0==0x0080_0090{let rdhi=((op>>16)&15)as usize;let rdlo=((op>>12)&15)as usize;let rs=((op>>8)&15)as usize;let rm=(op&15)as usize;let signed=op>>22&1!=0;let mut v=if signed{((self.r[rm]as i32 as i64)*(self.r[rs]as i32 as i64))as u64}else{self.r[rm]as u64*self.r[rs]as u64};if op>>21&1!=0{v=v.wrapping_add(((self.r[rdhi]as u64)<<32)|self.r[rdlo]as u64)}self.r[rdlo]=v as u32;self.r[rdhi]=(v>>32)as u32;if op>>20&1!=0{self.set_nz(self.r[rdhi]);if v==0{self.cpsr|=1<<30}else{self.cpsr&=!(1<<30)}}self.r[15]=pc+4;return}
        if op&0x0fc0_00f0==0x0000_0090{let rd=((op>>16)&15)as usize;let rn=((op>>12)&15)as usize;let rs=((op>>8)&15)as usize;let rm=(op&15)as usize;let mut v=self.r[rm].wrapping_mul(self.r[rs]);if op>>21&1!=0{v=v.wrapping_add(self.r[rn])}self.r[rd]=v;if op>>20&1!=0{self.set_nz(v)}if self.r[15]==pc+8{self.r[15]=pc+4}return}
        if op&0x0e00_0090==0x0000_0090{let rn=((op>>16)&15)as usize;let rd=((op>>12)&15)as usize;let pre=op>>24&1!=0;let up=op>>23&1!=0;let imm=op>>22&1!=0;let load=op>>20&1!=0;let off=if imm{((op>>8)&15)*16+(op&15)}else{self.r[(op&15)as usize]};let delta=if up{off}else{0u32.wrapping_sub(off)};let a=if pre{self.r[rn].wrapping_add(delta)}else{self.r[rn]};let ty=(op>>5)&3;if load{self.r[rd]=match ty{1=>self.read16(a)as u32,2=>self.read8(a)as i8 as i32 as u32,_=>self.read16(a)as i16 as i32 as u32}}else if ty==1{self.write16(a,self.r[rd]as u16)}if !pre||op>>21&1!=0{self.r[rn]=self.r[rn].wrapping_add(delta)}if self.r[15]==pc+8{self.r[15]=pc+4}return}
        match (op>>25)&7 {
            5=>{let mut d=((op&0x00ff_ffff)<<2)as i32;if d&0x0200_0000!=0{d|=!0x03ff_ffff}if op>>24&1!=0{self.r[14]=pc+4}self.r[15]=(pc.wrapping_add(8) as i32).wrapping_add(d)as u32;}
            4=>{let rn=((op>>16)&15)as usize;let list=op&0xffff;let up=op>>23&1!=0;let pre=op>>24&1!=0;let load=op>>20&1!=0;let mut addr=self.r[rn];for i in 0..16{let bit=if up{i}else{15-i};if list>>bit&1!=0{if pre{addr=if up{addr+4}else{addr-4}}if load{self.r[bit as usize]=self.read32(addr)}else{self.write32(addr,self.r[bit as usize])}if !pre{addr=if up{addr+4}else{addr-4}}}}if op>>21&1!=0{self.r[rn]=addr}}
            2|3=>{let rn=((op>>16)&15)as usize;let rd=((op>>12)&15)as usize;let mut off=if op>>25&1!=0{self.operand2(op&0xfff)}else{op&0xfff};if op>>23&1==0{off=(!off).wrapping_add(1)}let pre=op>>24&1!=0;let addr=if pre{self.r[rn].wrapping_add(off)}else{self.r[rn]};if op>>20&1!=0{self.r[rd]=if op>>22&1!=0{self.read8(addr)as u32}else{self.read32(addr)}}else if op>>22&1!=0{self.write8(addr,self.r[rd]as u8)}else{self.write32(addr,self.r[rd])}if !pre||op>>21&1!=0{self.r[rn]=self.r[rn].wrapping_add(off)}}
            0|1=>{let code=(op>>21)&15;let rn=self.r[((op>>16)&15)as usize];let rd=((op>>12)&15)as usize;let b=self.operand2(op);let ci=(self.cpsr>>29)&1;let res=match code{0=>rn&b,1=>rn^b,2=>rn.wrapping_sub(b),3=>b.wrapping_sub(rn),4=>rn.wrapping_add(b),5=>rn.wrapping_add(b).wrapping_add(ci),6=>rn.wrapping_sub(b).wrapping_sub(1-ci),7=>b.wrapping_sub(rn).wrapping_sub(1-ci),8=>rn&b,9=>rn^b,10=>rn.wrapping_sub(b),11=>rn.wrapping_add(b),12=>rn|b,13=>b,14=>rn&!b,_=>!b};let flags=op>>20&1!=0||matches!(code,8..=11);if !matches!(code,8..=11){self.r[rd]=res}if flags{match code{2|10=>self.set_sub_flags(rn,b,res),3=>self.set_sub_flags(b,rn,res),4|11=>self.set_add_flags(rn,b,res),5=>self.set_add_flags(rn,b.wrapping_add(ci),res),6=>self.set_sub_flags(rn,b.wrapping_add(1-ci),res),7=>self.set_sub_flags(b,rn.wrapping_add(1-ci),res),_=>self.set_nz(res)}}}
            _=>{}
        } if self.r[15]==pc.wrapping_add(8){self.r[15]=pc.wrapping_add(4)}
    }
    fn step_thumb(&mut self, op:u16) {
        let pc=self.r[15]; self.r[15]=pc+4;let mut wrote_pc=false;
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
        } else if op&0xfc00==0x4400 {let rs=((op>>3)&15)as usize;let rd=((op&7)|((op>>4)&8))as usize;match(op>>8)&3{0=>{self.r[rd]=self.r[rd].wrapping_add(self.r[rs]);if rd==15{wrote_pc=true}},1=>{let r=self.r[rd].wrapping_sub(self.r[rs]);self.set_sub_flags(self.r[rd],self.r[rs],r)},2=>{self.r[rd]=self.r[rs];if rd==15{wrote_pc=true}},_=>{let x=self.r[rs];self.cpsr=(self.cpsr&!0x20)|((x&1)<<5);self.r[15]=x&!1;wrote_pc=true}}
        } else if op&0xf800==0x4800 {let rd=((op>>8)&7)as usize;self.r[rd]=self.read32(((pc+4)&!3)+((op&255)as u32)*4)
        } else if op&0xf000==0x5000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let ro=((op>>6)&7)as usize;let a=self.r[rb].wrapping_add(self.r[ro]);match(op>>9)&7{0=>self.write32(a,self.r[rd]),1=>self.write16(a,self.r[rd]as u16),2=>self.write8(a,self.r[rd]as u8),3=>self.r[rd]=self.read8(a)as i8 as i32 as u32,4=>self.r[rd]=self.read32(a),5=>self.r[rd]=self.read16(a)as u32,6=>self.r[rd]=self.read8(a)as u32,_=>self.r[rd]=self.read16(a)as i16 as i32 as u32}
        } else if op&0xe000==0x6000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let load=op&0x0800!=0;let byte=op&0x1000!=0;let n=((op>>6)&31)as u32;let a=self.r[rb]+if byte{n}else{n*4};if load{self.r[rd]=if byte{self.read8(a)as u32}else{self.read32(a)}}else if byte{self.write8(a,self.r[rd]as u8)}else{self.write32(a,self.r[rd])}
        } else if op&0xf000==0x8000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let a=self.r[rb]+(((op>>6)&31)as u32)*2;if op&0x0800!=0{self.r[rd]=self.read16(a)as u32}else{self.write16(a,self.r[rd]as u16)}
        } else if op&0xf000==0x9000 {let rd=((op>>8)&7)as usize;let a=self.r[13]+((op&255)as u32)*4;if op&0x0800!=0{self.r[rd]=self.read32(a)}else{self.write32(a,self.r[rd])}
        } else if op&0xf000==0xa000 {let rd=((op>>8)&7)as usize;self.r[rd]=if op&0x0800!=0{self.r[13]}else{(pc+4)&!3}+((op&255)as u32)*4
        } else if op&0xf600==0xb400 {let pop=op&0x0800!=0;let extra=op&0x0100!=0;let list=op&255;if pop{for i in 0..8{if list>>i&1!=0{self.r[i]=self.read32(self.r[13]);self.r[13]+=4}}if extra{self.r[15]=self.read32(self.r[13])&!1;self.r[13]+=4;wrote_pc=true}}else{if extra{self.r[13]-=4;self.write32(self.r[13],self.r[14])}for i in(0..8).rev(){if list>>i&1!=0{self.r[13]-=4;self.write32(self.r[13],self.r[i])}}}
        } else if op&0xff00==0xb000 {let d=((op&127)as u32)*4;if op&0x80!=0{self.r[13]-=d}else{self.r[13]+=d}
        } else if op&0xf000==0xc000 {let rb=((op>>8)&7)as usize;let mut a=self.r[rb];for i in 0..8{if op>>i&1!=0{if op&0x0800!=0{self.r[i]=self.read32(a)}else{self.write32(a,self.r[i])}a+=4}}self.r[rb]=a
        } else if op&0xf000==0xd000 {let c=((op>>8)&15)as u32;if c==15{self.swi((op&255)as u8)}else if c<14&&self.cond(c){self.r[15]=(pc+4).wrapping_add(((op as i8 as i32)*2)as u32);wrote_pc=true}
        } else if op&0xf800==0xe000 {let d=(((op&0x7ff)as i16)<<5>>4)as i32;self.r[15]=(pc+4).wrapping_add(d as u32);wrote_pc=true
        } else if op&0xf800==0xf000 {self.r[14]=(pc+4).wrapping_add(((((op&0x7ff)as i16)<<5>>5)as i32 as u32)<<12)
        } else if op&0xf800==0xf800 {let t=self.r[14].wrapping_add(((op&0x7ff)as u32)*2);self.r[14]=(pc+2)|1;self.r[15]=t;wrote_pc=true}
        if !wrote_pc&&self.r[15]==pc+4{self.r[15]=pc+2}
    }
    fn step(&mut self){let pc=self.r[15];if self.cpsr&0x20!=0{let op=self.read16(pc);self.step_thumb(op);self.cycles+=1}else{let op=self.read32(pc);self.step_arm(op);self.cycles+=1}}
    fn vblank_callback(&mut self){if self.read16(0x0400_0200)&1==0||self.read16(0x0400_0208)&1==0||self.read16(0x0400_0004)&8==0{return}if self.irq_cb==0{for a in(0x0300_0000..0x0300_7ff8).step_by(4){let p=self.read32(a);if self.read32(a+4)==1&&p&1!=0&&matches!(p>>24,0x02|0x03|0x08..=0x0d){self.irq_cb=p;break}}}let cb=self.irq_cb;if cb==0{return}let saved=self.r;let saved_cpsr=self.cpsr;self.r[14]=0x0f00_0001;self.r[15]=cb&!1;self.cpsr=(self.cpsr&!0x20)|((cb&1)<<5);self.irq_steps=0;for n in 0..100{self.irq_steps=n;if self.r[15]==0x0f00_0000{break}self.step()}self.irq_pc=self.r[15];self.r=saved;self.cpsr=saved_cpsr;}
    fn text_bg_pixel(&self,bg:usize,x:usize,y:usize)->Option<(u16,u16)>{let cnt=self.read16(0x0400_0008+(bg as u32)*2);let sx=(x+self.read16(0x0400_0010+(bg as u32)*4)as usize)&511;let sy=(y+self.read16(0x0400_0012+(bg as u32)*4)as usize)&511;let size=(cnt>>14)&3;let(w,h)=match size{0=>(256,256),1=>(512,256),2=>(256,512),_=>(512,512)};let px=sx%w;let py=sy%h;let block=(px/256)+(py/256)*(w/256);let map=(0x0600_0000+(((cnt>>8)&31)as u32)*0x800+(block as u32)*0x800)+((((py&255)/8)*32+(px&255)/8)as u32)*2;let e=self.read16(map);let mut tx=px&7;let mut ty=py&7;if e&0x400!=0{tx=7-tx}if e&0x800!=0{ty=7-ty}let tile=(e&0x3ff)as u32;let chr=0x0600_0000+(((cnt>>2)&3)as u32)*0x4000;if cnt&0x80!=0{let ix=self.read8(chr+tile*64+(ty*8+tx)as u32)as u16;if ix==0{None}else{Some((self.read16(0x0500_0000+(ix as u32)*2),cnt&3))}}else{let b=self.read8(chr+tile*32+(ty*4+tx/2)as u32);let ix=if tx&1==0{b&15}else{b>>4};if ix==0{None}else{let pal=(e>>12)as u32;Some((self.read16(0x0500_0000+(pal*16+ix as u32)*2),cnt&3))}}}
    fn affine_bg_pixel(&self,bg:usize,x:usize,y:usize)->Option<(u16,u16)>{let cnt=self.read16(0x0400_0008+(bg as u32)*2);let o=0x0400_0020+((bg-2)as u32)*0x10;let pa=self.read16(o)as i16 as i32;let pb=self.read16(o+2)as i16 as i32;let pc=self.read16(o+4)as i16 as i32;let pd=self.read16(o+6)as i16 as i32;let sign28=|v:u32|->i32{((v<<4)as i32)>>4};let rx=sign28(self.read32(o+8));let ry=sign28(self.read32(o+12));let mut sx=(rx+pa*x as i32+pb*y as i32)>>8;let mut sy=(ry+pc*x as i32+pd*y as i32)>>8;let size=128i32<<((cnt>>14)&3);if cnt&0x2000!=0{sx=sx.rem_euclid(size);sy=sy.rem_euclid(size)}else if sx<0||sy<0||sx>=size||sy>=size{return None}let map=0x0600_0000+(((cnt>>8)&31)as u32)*0x800;let tiles=(size/8)as u32;let tile=self.read8(map+(sy as u32/8)*tiles+sx as u32/8)as u32;let chr=0x0600_0000+(((cnt>>2)&3)as u32)*0x4000;let ix=self.read8(chr+tile*64+((sy as u32&7)*8)+(sx as u32&7))as u32;if ix==0{None}else{Some((self.read16(0x0500_0000+ix*2),cnt&3))}}
    fn obj_pixel(&self,x:usize,y:usize,dc:u16)->Option<(u16,u16)>{let mut best:Option<(u16,u16,usize)>=None;let dims=[[(8,8),(16,16),(32,32),(64,64)],[(16,8),(32,8),(32,16),(64,32)],[(8,16),(8,32),(16,32),(32,64)]];for n in 0..128{let o=n*8;let a0=u16::from_le_bytes([self.oam[o],self.oam[o+1]]);let a1=u16::from_le_bytes([self.oam[o+2],self.oam[o+3]]);let a2=u16::from_le_bytes([self.oam[o+4],self.oam[o+5]]);if a0&0x0300==0x0200||a0&0x0c00==0x0800{continue}let shape=((a0>>14)&3)as usize;if shape==3{continue}let size=((a1>>14)&3)as usize;let(w,h)=dims[shape][size];let ox=(a1&0x1ff)as i32;let oy=(a0&0xff)as i32;let mut px=x as i32-ox;if px< -256{px+=512}let mut py=y as i32-oy;if py< -128{py+=256}if px<0||py<0||px>=w||py>=h{continue}if a0&0x0100==0{if a1&0x1000!=0{px=w-1-px}if a1&0x2000!=0{py=h-1-py}}else{continue}let color256=a0&0x2000!=0;let base=(a2&0x3ff)as u32&if color256{!1}else{!0};let stride=if dc&0x40!=0{(w/8)as u32*if color256{2}else{1}}else{32};let tile=base+(py as u32/8)*stride+(px as u32/8)*if color256{2}else{1};let addr=0x0601_0000+tile*32+(py as u32&7)*if color256{8}else{4}+(px as u32&7)/if color256{1}else{2};let b=self.read8(addr);let ix=if color256{b}else if px&1==0{b&15}else{b>>4};if ix==0{continue}let pi=if color256{ix as u32}else{((a2>>12)as u32)*16+ix as u32};let c=self.read16(0x0500_0200+pi*2);let p=(a2>>10)&3;if best.map_or(true,|q|(p,n)<(q.1,q.2)){best=Some((c,p,n))}}best.map(|q|(q.0,q.1))}
    fn rgba(c:u16)->u32{fn cv(v:u16)->u32{((v as u32)<<3)|((v as u32)>>2)}let r=cv(c&31);let g=cv((c>>5)&31);let b=cv((c>>10)&31);0xff00_0000|(b<<16)|(g<<8)|r}
    fn alpha(c:u16,d:u16,a:u16,b:u16)->u16{let f=|s:u16,t:u16|->u16{(((s as u32*a as u32+t as u32*b as u32)>>4).min(31))as u16};f(c&31,d&31)|(f((c>>5)&31,(d>>5)&31)<<5)|(f((c>>10)&31,(d>>10)&31)<<10)}
    fn brightness(c:u16,y:u16,up:bool)->u16{let f=|v:u16|->u16{if up{v+(((31-v)as u32*y as u32)>>4)as u16}else{v-(((v as u32*y as u32)>>4)as u16)}};f(c&31)|(f((c>>5)&31)<<5)|(f((c>>10)&31)<<10)}
    fn render(&mut self){let dc=self.read16(0x0400_0000);let mode=dc&7;if dc&0x80!=0{self.fb.fill(0xffff_ffff);return}let bc=self.read16(0x0400_0050);let ba=self.read16(0x0400_0052);let by=self.read16(0x0400_0054).min(16);for y in 0..H{for x in 0..W{let(mut c,bgp,mut layer)=match mode{0..=2=>{let mut best=(self.read16(0x0500_0000),4u16,4usize);for bg in 0..4{if dc>>(8+bg)&1==0{continue}let px=if mode==0||mode==1&&bg<2{self.text_bg_pixel(bg,x,y)}else if mode==1&&bg==2||mode==2&&bg>=2{self.affine_bg_pixel(bg,x,y)}else{None};if let Some((c,p))=px{if(p,bg)<(best.1,best.2){best=(c,p,bg)}}}(best.0,best.1,if best.2<4{1u16<<best.2}else{32})},3=>(self.read16(0x0600_0000+((y*W+x)*2)as u32),self.read16(0x0400_000c)&3,4),4=>{let page=if dc&0x10!=0{0xa000}else{0};let ix=self.read8(0x0600_0000+page+(y*W+x)as u32)as u32;(self.read16(0x0500_0000+ix*2),self.read16(0x0400_000c)&3,4)},5 if x<160&&y<128=>{let page=if dc&0x10!=0{0xa000}else{0};(self.read16(0x0600_0000+page+((y*160+x)*2)as u32),self.read16(0x0400_000c)&3,4)},_=>(self.read16(0x0500_0000),4,32)};if dc&0x1000!=0{if let Some((oc,op))=self.obj_pixel(x,y,dc){if op<=bgp{c=oc;layer=16}}}if bc&layer!=0{match bc>>6&3{1 if bc&0x2000!=0=>c=Self::alpha(c,self.read16(0x0500_0000),(ba&31).min(16),((ba>>8)&31).min(16)),2=>c=Self::brightness(c,by,true),3=>c=Self::brightness(c,by,false),_=>{}}}self.fb[y*W+x]=Self::rgba(c)}}}
    fn run_frame(&mut self){let target=self.cycles+FRAME_CYCLES;if self.frame_no>0{self.vblank_callback()}self.halted=false;while self.cycles<target&&!self.halted{self.step()}self.cycles=target;for ch in 0..4{self.run_dma(ch,1)}for _ in 0..160{for ch in 0..4{self.run_dma(ch,2)}}self.render();if self.frame_no==0{self.fb.fill(0xffff_ffff)}else if self.frame_no<3{self.fb.fill(0xff00_0000)}let first=self.frame_no==0;self.frame_no+=1;self.audio_phase+=FRAME_CYCLES*32768;let mut n=(self.audio_phase/16_777_216)as usize;self.audio_phase%=16_777_216;if first{n=2048}let sc=self.read16(0x0400_0082);for i in 0..n{if self.fifo_a.len()<=16{for ch in 1..=2{self.run_dma(ch,3)}}if self.fifo_b.len()<=16{for ch in 1..=2{self.run_dma(ch,3)}}let a=self.fifo_a.pop_front().unwrap_or(0)as i32*if sc&4!=0{256}else{128};let b=self.fifo_b.pop_front().unwrap_or(0)as i32*if sc&8!=0{256}else{128};let l=(if sc&0x200!=0{a}else{0})+(if sc&0x2000!=0{b}else{0});let r=(if sc&0x100!=0{a}else{0})+(if sc&0x1000!=0{b}else{0});self.audio[i*2]=l.clamp(-32768,32767)as i16;self.audio[i*2+1]=r.clamp(-32768,32767)as i16}self.audio_pairs=n;}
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
#[no_mangle] pub extern "C" fn emu_debug_irq_steps()->u32{emu().lock().unwrap().irq_steps}
#[no_mangle] pub extern "C" fn emu_debug_irq_pc()->u32{emu().lock().unwrap().irq_pc}
