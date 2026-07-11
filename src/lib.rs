use std::sync::{Mutex, OnceLock};
use std::collections::VecDeque;

const ROM_CAP: usize = 32 * 1024 * 1024;
const W: usize = 240;
const H: usize = 160;
const FRAME_CYCLES: u64 = 280_896;
const BIOS: &[u8; 0x4000] = include_bytes!("../spec/gba_bios_stub.bin");

struct Gba {
    has_rumble: bool,
    rom: Box<[u8]>, rom_len: usize,
    ewram: Box<[u8]>, iwram: Box<[u8]>, io: Box<[u8]>,
    palette: Box<[u8]>, vram: Box<[u8]>, oam: Box<[u8]>, sram: Box<[u8]>,save_kind:u8,eeprom_addr:usize,eeprom_busy:u64,eeprom_bits:u8,flash_stage:u8,flash_bank:usize,flash_id:bool,flash_1m:bool,has_gpio:bool,has_rtc:bool,has_solar:bool,solar_count:u16,has_tilt:bool,tilt_stage:u8,has_gyro:bool,gyro_bits:u8,rumble_on:bool,gpio_data:u8,gpio_dir:u8,gpio_ctrl:u8,rtc_cmd:u8,rtc_cmd_bits:u8,rtc_out:u64,rtc_out_bits:u8,rtc_in:u64,rtc_in_bits:u8,rtc_expect:u8,rtc_kind:u8,rtc_sio:u8,rtc_control:u8,rtc_regs:[u8;7],rtc_set_cycle:u64,rtc_irq_minute:u64,
    fb: Box<[u32]>, audio: Vec<i16>, audio_pairs: usize,
    r: [u32; 16], cpsr: u32,bank_sp:[u32;6],bank_lr:[u32;6],spsr:[u32;6],usr_r8_12:[u32;5],fiq_r8_12:[u32;5], cycles: u64, bios_latch:u32,bios_hle:bool,memctl:u32, keys: u16, halted: bool, halt_mask:u16,halt_intr:bool,halt_stop:bool,sio_end:u64,sio_send:u16, audio_phase:u64, frame_no:u64,frame_deadline:u64,irq_cb:u32,irq_steps:u32,irq_pc:u32,last_dispcnt_pc:u32,dispcnt_writes:u32,fifo_a:VecDeque<i8>,fifo_b:VecDeque<i8>,fifo_phase:[u64;2],fifo_hold:[i8;2],psg_phase:[u64;2],psg_active:[bool;2],wave_phase:u64,wave_active:bool,wave_ram:[u8;32],noise_phase:u64,noise_lfsr:u16,noise_output:bool,noise_active:bool,timer_start:[u64;4],timer_base:[u16;4],timer_reload:[u16;4],timer_seen:[u64;4],timer_total:[u64;4],dma_src_writes:[u32;4],dma_src_pc:[u32;4],in_vblank:bool,in_hblank:bool,scanline_override:u8,vcount_write_lines:[u64;4],blank_prefix:u8,blank_suffix:u8,preblank_dispcnt:u8,dma_src_cur:[u32;4],dma_dst_cur:[u32;4],audio_hp_x:[i32;2],audio_hp_y:[i32;2],audio_delay:[[i32;3];2],audio_delay_pos:usize,last_fetch_pc:u32,last_exec_pc:u32,last_fetch_thumb:bool,open_bus:u32,psg_clock:u64,psg_env_vol:[u8;4],psg_env_count:[u8;4],psg_length:[u16;4],psg_sweep_freq:u16,psg_sweep_count:u8,psg_sweep_neg:bool,swi_jump:bool,
}

impl Gba {
    fn new() -> Self {
        Self {
            has_rumble: false,
            rom: vec![0; ROM_CAP].into_boxed_slice(), rom_len: 0,
            ewram: vec![0; 0x40000].into_boxed_slice(), iwram: vec![0; 0x8000].into_boxed_slice(),
            io: vec![0; 0x400].into_boxed_slice(), palette: vec![0; 0x400].into_boxed_slice(),
            vram: vec![0; 0x18000].into_boxed_slice(), oam: vec![0; 0x400].into_boxed_slice(),
            sram: vec![0xff; 0x20000].into_boxed_slice(),save_kind:0,eeprom_addr:0,eeprom_busy:0,eeprom_bits:0,flash_stage:0,flash_bank:0,flash_id:false,flash_1m:false,has_gpio:false,has_rtc:false,has_solar:false,solar_count:0,has_tilt:false,tilt_stage:0,has_gyro:false,gyro_bits:0,rumble_on:false,gpio_data:0,gpio_dir:0,gpio_ctrl:0,rtc_cmd:0,rtc_cmd_bits:0,rtc_out:0,rtc_out_bits:0,rtc_in:0,rtc_in_bits:0,rtc_expect:0,rtc_kind:0,rtc_sio:0,rtc_control:0x40,rtc_regs:[0,1,1,0,0,0,0],rtc_set_cycle:0,rtc_irq_minute:0, fb: vec![0xff00_0000; W*H].into_boxed_slice(),
            audio: vec![0; 2_097_152], audio_pairs: 0,
            r: [0; 16], cpsr: 0xd3,bank_sp:[0;6],bank_lr:[0;6],spsr:[0;6],usr_r8_12:[0;5],fiq_r8_12:[0;5], cycles: 0, bios_latch:0,bios_hle:false,memctl:0x0d00_0020, keys: 0, halted:false, halt_mask:0,halt_intr:false,halt_stop:false,sio_end:0,sio_send:0, audio_phase:0,frame_no:0,frame_deadline:0,irq_cb:0,irq_steps:0,irq_pc:0,last_dispcnt_pc:0,dispcnt_writes:0,fifo_a:VecDeque::with_capacity(64),fifo_b:VecDeque::with_capacity(64),fifo_phase:[0;2],fifo_hold:[0;2],psg_phase:[0;2],psg_active:[false;2],wave_phase:0,wave_active:false,wave_ram:[0;32],noise_phase:0,noise_lfsr:0x4000,noise_output:false,noise_active:false,timer_start:[0;4],timer_base:[0;4],timer_reload:[0;4],timer_seen:[0;4],timer_total:[0;4],dma_src_writes:[0;4],dma_src_pc:[0;4],in_vblank:false,in_hblank:false,scanline_override:0xff,vcount_write_lines:[0;4],blank_prefix:0,blank_suffix:0xff,preblank_dispcnt:0,dma_src_cur:[0;4],dma_dst_cur:[0;4],audio_hp_x:[0;2],audio_hp_y:[0;2],audio_delay:[[0;3];2],audio_delay_pos:0,last_fetch_pc:u32::MAX,last_exec_pc:u32::MAX,last_fetch_thumb:false,open_bus:0,psg_clock:0,psg_env_vol:[0;4],psg_env_count:[0;4],psg_length:[0;4],psg_sweep_freq:0,psg_sweep_count:0,psg_sweep_neg:false,swi_jump:false,
        }
    }
    fn reset(&mut self) {
        let rtc_now=self.rtc_now_regs();
        let eeprom_bits=self.eeprom_bits;
        let eeprom_busy=self.eeprom_busy.saturating_sub(self.cycles);
        self.ewram.fill(0); self.iwram.fill(0); self.io.fill(0); self.palette.fill(0);
        self.vram.fill(0); self.oam.fill(0); self.fb.fill(0xffff_ffff);
        self.r = [0; 16]; self.r[15] = 0; self.cpsr = 0xd3;self.bank_sp=[0;6];self.bank_lr=[0;6];self.spsr=[0;6];self.usr_r8_12=[0;5];self.fiq_r8_12=[0;5]; self.cycles = 0;self.bios_latch=0;self.bios_hle=false;self.memctl=0x0d00_0020; self.audio_pairs = 0;self.halted=false;self.halt_mask=0;self.halt_intr=false;self.halt_stop=false;self.sio_end=0;self.sio_send=0;self.audio_phase=0;self.frame_no=0;self.frame_deadline=0;self.irq_cb=0;self.irq_steps=0;self.irq_pc=0;self.last_dispcnt_pc=0;self.dispcnt_writes=0;self.fifo_a.clear();self.fifo_b.clear();self.fifo_phase=[0;2];self.fifo_hold=[0;2];self.psg_phase=[0;2];self.psg_active=[false;2];self.wave_phase=0;self.wave_active=false;self.wave_ram=[0;32];self.noise_phase=0;self.noise_lfsr=0x4000;self.noise_output=false;self.noise_active=false;self.timer_start=[0;4];self.timer_base=[0;4];self.timer_reload=[0;4];self.timer_seen=[0;4];self.timer_total=[0;4];self.dma_src_writes=[0;4];self.dma_src_pc=[0;4];self.in_vblank=false;self.in_hblank=false;self.scanline_override=0xff;self.vcount_write_lines=[0;4];self.blank_prefix=0;self.blank_suffix=0xff;self.preblank_dispcnt=0;self.dma_src_cur=[0;4];self.dma_dst_cur=[0;4];self.audio_hp_x=[0;2];self.audio_hp_y=[0;2];self.audio_delay=[[0;3];2];self.audio_delay_pos=0;self.last_fetch_pc=u32::MAX;self.last_exec_pc=u32::MAX;self.last_fetch_thumb=false;self.open_bus=0;self.psg_clock=0;self.psg_env_vol=[0;4];self.psg_env_count=[0;4];self.psg_length=[0;4];self.psg_sweep_freq=0;self.psg_sweep_count=0;self.psg_sweep_neg=false;self.swi_jump=false;self.eeprom_addr=0;self.eeprom_busy=0;self.eeprom_bits=0;self.flash_stage=0;self.flash_bank=0;self.flash_id=false;self.solar_count=0;self.tilt_stage=0;self.gyro_bits=0;self.rumble_on=false;self.gpio_data=0;self.gpio_dir=0;self.gpio_ctrl=0;self.rtc_cmd=0;self.rtc_cmd_bits=0;self.rtc_out=0;self.rtc_out_bits=0;self.rtc_in=0;self.rtc_in_bits=0;self.rtc_expect=0;self.rtc_kind=0;self.rtc_sio=0;self.rtc_regs=rtc_now;self.rtc_set_cycle=0;
        self.audio_phase=4_194_304;
        self.eeprom_bits=eeprom_bits;self.eeprom_busy=eeprom_busy;
        self.io[0]=0x80;
        self.write16(0x0400_0020,0x100);self.write16(0x0400_0026,0x100);self.write16(0x0400_0030,0x100);self.write16(0x0400_0036,0x100);
        self.io[0x88]=0;self.io[0x89]=2;
        self.io[0x128]=4;
        let k=((!self.keys)&0x03ff).to_le_bytes();self.io[0x130]=k[0];self.io[0x131]=k[1];
        self.rtc_irq_minute=self.rtc_minute_key();
    }
    fn map_vram(a: u32) -> usize { let mut x=(a as usize)&0x1ffff; if x>=0x18000{x-=0x8000} x }
    fn raw_bios32(a:u32)->u32{let b=(a&!3)as usize;let v=u32::from_le_bytes([*BIOS.get(b).unwrap_or(&0),*BIOS.get(b+1).unwrap_or(&0),*BIOS.get(b+2).unwrap_or(&0),*BIOS.get(b+3).unwrap_or(&0)]);v.rotate_right((a&3)*8)}
    fn is_eeprom_addr(&self,a:u32)->bool{a>>24==0x0d&&(self.rom_len<=0x0100_0000||a&0x00ff_ffff>=0x00ff_ff00)}
    fn cart_fetch_cycles(&self,pc:u32,thumb:bool,seq:bool)->u64{let w=self.read16(0x0400_0204);let region=((pc>>24).saturating_sub(8)/2).min(2);let(n,s)=match region{0=>([5,4,3,9][((w>>2)&3)as usize],if w&0x10!=0{2}else{3}),1=>([5,4,3,9][((w>>5)&3)as usize],if w&0x80!=0{2}else{5}),_=>([5,4,3,9][((w>>8)&3)as usize],if w&0x400!=0{2}else{9})};let seq=seq&&pc&0x1ffff!=0;if thumb{if seq{s}else{n}}else if seq{s*2}else{n+s}}
    fn video_bus_busy(&self)->bool{let line=if self.scanline_override!=0xff{self.scanline_override}else{((self.cycles%FRAME_CYCLES)/1232)as u8};self.io[0]&0x80==0&&line<160&&!self.in_hblank&&self.cycles%1232<960}
    fn data_cycles_seq(&self,a:u32,word:bool,seq:bool)->u64{let a=if word{a&!3}else{a&!1};match a>>24{0x02=>if self.memctl&1!=0||self.memctl&0x20==0{1}else{(16-((self.memctl>>24)&15)as u64)*if word{2}else{1}},0x05|0x06=>(if word{2}else{1})+self.video_bus_busy()as u64,0x04=>1,0x07=>1+self.video_bus_busy()as u64,0x08..=0x0d=>self.cart_fetch_cycles(a,true,seq)+if word{self.cart_fetch_cycles(a+2,true,true)}else{0},0x0e|0x0f=>[5,4,3,9][(self.read16(0x0400_0204)&3)as usize],_=>1}}
    fn data_cycles(&self,a:u32,word:bool)->u64{self.data_cycles_seq(a,word,false)}
    fn thumb_refill_cycle(&self,target:u32)->u64{if matches!(target>>24,0x08..=0x0d){self.cart_fetch_cycles(target.wrapping_add(2),true,true)}else{1}}
    fn arm_refill_cycle(&self,target:u32)->u64{if matches!(target>>24,0x08..=0x0d){self.cart_fetch_cycles(target.wrapping_add(4),true,true)}else{1}}
    fn update_key_irq(&mut self){let ctl=self.read16(0x0400_0132);if ctl&0x4000==0{return}let selected=ctl&0x03ff;let hit=if ctl&0x8000!=0{self.keys&selected==selected}else{self.keys&selected!=0};if hit{self.io[0x203]|=0x10}}
    fn current_vcount(&self)->u8{if self.scanline_override!=0xff{self.scanline_override}else if self.in_vblank{160}else{((self.cycles%FRAME_CYCLES)/1232)as u8}}
    fn vcount_irq_active(&self)->bool{self.io[4]&0x20!=0&&self.io[5]==self.current_vcount()}
    fn vcount_write_seen(&self,line:u8)->bool{self.vcount_write_lines[line as usize/64]>>(line&63)&1!=0}
    fn update_vcount_irq(&mut self,was_active:bool){if !was_active&&self.vcount_irq_active(){let line=self.current_vcount();self.vcount_write_lines[line as usize/64]|=1u64<<(line&63);self.io[0x202]|=4}}
    fn start_uart_send(&mut self){if self.io[0x129]&0x30!=0x30{return}let fifo=self.io[0x129]&1!=0;if !fifo{self.sio_send&=0x1fff}if self.io[0x128]&0x10==0||self.io[0x129]&4==0{return}if self.sio_end!=0{let queued=self.sio_send>>13;if fifo&&queued<4{let next=queued+1;self.sio_send=(self.sio_send&0x1fff)|(next<<13);if next<4{self.io[0x128]&=!0x10}}return}if self.io[0x128]&4!=0{return}let data=if self.io[0x128]&0x80!=0{8}else{7};let parity=if self.io[0x129]&2!=0{1}else{0};let baud=[1748u64,437,291,146][(self.io[0x128]&3)as usize];self.sio_end=self.cycles+(data+parity+2)*baud;if fifo{self.io[0x128]&=!0x10}}
    fn update_sio(&mut self){if self.sio_end==0||self.cycles<self.sio_end{return}self.sio_end=0;if self.io[0x129]&0x30==0x30{let queued=self.sio_send>>13;if self.io[0x129]&1!=0&&queued!=0{self.sio_send=(self.sio_send&0x1fff)|((queued-1)<<13);self.io[0x128]|=0x10;self.start_uart_send()}else{self.io[0x128]&=!0x10}return}self.io[0x128]&=!0x80;if self.io[0x129]&0x30==0x20{let send=self.sio_send.to_le_bytes();self.io[0x120..0x128].fill(0xff);self.io[0x120..0x122].copy_from_slice(&send)}else if self.io[0x129]&0x10!=0{self.io[0x120..0x124].fill(0xff)}else{self.io[0x12a]=0xff}if self.io[0x129]&0x40!=0{self.io[0x202]|=0x80}}
    fn halt_slice_end(&self,target:u64)->u64{let mut next=self.cycles.saturating_add(64).min(target);if self.halt_stop{return next}if self.sio_end>self.cycles{next=next.min(self.sio_end)}for n in 0..4{if self.io[0x102+n*4]&0xc0!=0xc0{continue}if let Some(period)=self.timer_period_cycles(n){let phase=self.timer_phase_cycles(n)%period.max(1);next=next.min(self.cycles.saturating_add(period.saturating_sub(phase)))}}next}
    fn clear_sound_state(&mut self){self.fifo_a.clear();self.fifo_b.clear();self.fifo_phase=[0;2];self.fifo_hold=[0;2];self.psg_phase=[0;2];self.psg_active=[false;2];self.wave_phase=0;self.wave_active=false;self.wave_ram.fill(0);self.noise_phase=0;self.noise_lfsr=0x4000;self.noise_output=false;self.noise_active=false;self.psg_clock=0;self.psg_env_vol=[0;4];self.psg_env_count=[0;4];self.psg_length=[0;4];self.psg_sweep_freq=0;self.psg_sweep_count=0;self.psg_sweep_neg=false}
    fn power_off_psg(&mut self){self.psg_phase=[0;2];self.psg_active=[false;2];self.wave_phase=0;self.wave_active=false;self.noise_phase=0;self.noise_lfsr=0x4000;self.noise_output=false;self.noise_active=false;self.psg_clock=0;self.psg_env_vol=[0;4];self.psg_env_count=[0;4];self.psg_length=[0;4];self.psg_sweep_freq=0;self.psg_sweep_count=0;self.psg_sweep_neg=false}
    fn timer_ticks(&self,n:usize)->u64{let ctl=self.io[0x102+n*4];if ctl&0x80==0{return 0}if ctl&4!=0&&n>0{let p=n-1;let mut over=self.timer_overflows(p);if self.timer_ticks(p)>0&&self.timer_phase_cycles(p)==0{over=over.saturating_sub(1)}over.saturating_sub(self.timer_start[n])}else{let div=[1u64,64,256,1024][(ctl&3)as usize];self.cycles.saturating_sub(self.timer_start[n])/div}}
    fn timer_overflows(&self,n:usize)->u64{self.timer_total[n]+self.timer_ticks(n)/(0x1_0000u64-self.timer_base[n]as u64).max(1)}
    fn timer_value(&self,n:usize)->u16{let ctl=self.io[0x102+n*4];if ctl&0x80==0{return self.timer_base[n]}let ticks=self.timer_ticks(n);let span=0x1_0000u64-self.timer_base[n]as u64;if ticks<span{self.timer_base[n].wrapping_add(ticks as u16)}else{self.timer_base[n].wrapping_add(((ticks-span)%span.max(1))as u16)}}
    fn timer_snapshot_after(&mut self,n:usize,delay:u64)->(u16,u64){let now=self.cycles;let start=self.timer_start;let base=self.timer_base;let total=self.timer_total;let seen=self.timer_seen;let irq=[self.io[0x202],self.io[0x203]];self.cycles=self.cycles.saturating_add(delay);self.update_timers();let value=self.timer_value(n);let over=self.timer_overflows(n);let future_irq=self.io[0x202];self.cycles=now;self.timer_start=start;self.timer_base=base;self.timer_total=total;self.timer_seen=seen;self.io[0x202]=irq[0]|future_irq&0x78;self.io[0x203]=irq[1];(value,over)}
    fn timer_period_cycles(&self,n:usize)->Option<u64>{let ctl=self.io[0x102+n*4];if ctl&0x80==0{return None}let span=0x1_0000u64-self.timer_base[n]as u64;if n>0&&ctl&4!=0{Some(span.saturating_mul(self.timer_period_cycles(n-1)?))}else{Some(span.saturating_mul([1u64,64,256,1024][(ctl&3)as usize]))}}
    fn timer_phase_cycles(&self,n:usize)->u64{let ctl=self.io[0x102+n*4];if ctl&0x80==0{return 0}let span=0x1_0000u64-self.timer_base[n]as u64;let ticks=self.timer_ticks(n)%span.max(1);if n>0&&ctl&4!=0{ticks.saturating_mul(self.timer_period_cycles(n-1).unwrap_or(0)).saturating_add(self.timer_phase_cycles(n-1))}else{ticks*[1u64,64,256,1024][(ctl&3)as usize]}}
    fn select_fifo_timer(&mut self,q:usize,n:usize){self.fifo_phase[q]=self.timer_phase_cycles(n).saturating_mul(32768)}
    fn update_timers(&mut self){for n in 0..4{let ctl=self.io[0x102+n*4];if ctl&0x80==0{continue}let over=self.timer_overflows(n);if over>self.timer_seen[n]{if ctl&0x40!=0{let bit=3+n;self.io[0x202+bit/8]|=1<<(bit&7)}let span=0x1_0000u64-self.timer_base[n]as u64;let unit=if ctl&4!=0&&n>0{span}else{span*[1u64,64,256,1024][(ctl&3)as usize]};if self.timer_reload[n]!=self.timer_base[n]{self.timer_start[n]+=unit;self.timer_total[n]+=1;self.timer_base[n]=self.timer_reload[n]}else{let local=over-self.timer_total[n];self.timer_start[n]+=unit*local;self.timer_total[n]+=local}self.timer_seen[n]=self.timer_overflows(n)}}}
    fn gpio_off(&self,a:u32)->Option<u32>{if !self.has_gpio||!matches!(a>>24,0x08..=0x0d){return None}let o=a.wrapping_sub(0x0800_0000)&0x01ff_ffff;if(0xc4..=0xc9).contains(&o){Some(o)}else{None}}
    fn detect_save(data:&[u8])->(bool,u8){let has=|id:&[u8]|(0..=data.len().saturating_sub(id.len())).step_by(4).any(|i|data.get(i..i+id.len())==Some(id));let flash_1m=has(b"FLASH1M_V");let flash=flash_1m||has(b"FLASH512_V")||has(b"FLASH_V");let sram=has(b"SRAM_V")||has(b"SRAM_F_V");(flash_1m,if has(b"EEPROM_V"){2}else if flash{1}else if sram{3}else{0})}
    fn detect_peripherals(data:&[u8])->(bool,bool,bool,bool,bool){let code=data.get(0xac).copied();let gpio=data.get(0xc4..0xca).is_some_and(|p|p.iter().all(|&v|v==0));let solar=gpio&&code==Some(b'U');let gyro=gpio&&code==Some(b'R');let rumble=gpio&&matches!(code,Some(b'R'|b'V'));(solar||data.windows(8).any(|w|w==b"SIIRTC_V"),solar,gpio&&code==Some(b'K'),gyro,rumble)}
    fn bcd(v:u64)->u8{((v/10)<<4|v%10)as u8}
    fn unbcd(v:u8)->u64{((v>>4)as u64)*10+(v&15)as u64}
    fn rtc_now_regs(&self)->[u8;7]{let leap=|y:u64|y%4==0;let md=[31u64,28,31,30,31,30,31,31,30,31,30,31];let yy=Self::unbcd(self.rtc_regs[0]).min(99);let mon=Self::unbcd(self.rtc_regs[1]).clamp(1,12);let day=Self::unbcd(self.rtc_regs[2]).max(1);let mut base_days=0;for y in 0..yy{base_days+=if leap(y){366}else{365}}for m in 1..mon{base_days+=md[m as usize-1]+if m==2&&leap(yy){1}else{0}}base_days+=day-1;let mut hour=Self::unbcd(self.rtc_regs[4]&0x3f).min(23);if self.rtc_control&0x40==0{hour%=12;if self.rtc_regs[4]&0x80!=0{hour+=12}}let base_sec=base_days*86400+hour*3600+Self::unbcd(self.rtc_regs[5]).min(59)*60+Self::unbcd(self.rtc_regs[6]).min(59);let elapsed=self.cycles.saturating_sub(self.rtc_set_cycle)/16_777_216;let total=base_sec+elapsed;let days=total/86400;let mut d=days%36_525;let mut y=0;while y<99{let n=if leap(y){366}else{365};if d<n{break}d-=n;y+=1}let mut m=1;loop{let n=md[m-1]+if m==2&&leap(y){1}else{0};if d<n{break}d-=n;m+=1}let tod=total%86400;let h=tod/3600;let hour_out=if self.rtc_control&0x40!=0{Self::bcd(h)|if h>=12{0x80}else{0}}else{Self::bcd(h%12)|if h>=12{0x80}else{0}};[Self::bcd(y),Self::bcd(m as u64),Self::bcd(d+1),((self.rtc_regs[3]as u64+days.saturating_sub(base_days))%7)as u8,hour_out,Self::bcd(tod/60%60),Self::bcd(tod%60)]}
    fn rtc_minute_key(&self)->u64{let r=self.rtc_now_regs();[r[0],r[1],r[2],r[4],r[5]].into_iter().fold(0,|v,b|(v<<8)|b as u64)}
    fn update_rtc_irq(&mut self){if !self.has_rtc{return}let minute=self.rtc_minute_key();if minute!=self.rtc_irq_minute&&self.rtc_control&8!=0{self.io[0x203]|=0x20}self.rtc_irq_minute=minute}
    fn rtc_bus_regs(&self)->[u8;7]{self.rtc_now_regs()}
    fn rtc_start_command(&mut self,c:u8){let mut kind=4;let mut read=false;if c&15==6{let q=(c>>4)&7;read=c&0x80!=0;kind=match q{0=>0,4=>1,2=>2,6=>3,1=>5,_=>4}}else if c&0xf0==0x60{let q=c&7;read=q&1!=0;kind=match q{0|1=>0,2|3=>1,4|5=>2,_=>3}}self.rtc_kind=kind;self.rtc_in=0;self.rtc_in_bits=0;self.rtc_expect=match kind{1=>1,2=>7,3=>3,_=>0};if kind==0{self.rtc_control=0;self.rtc_regs=[0,1,1,0,0,0,0];self.rtc_set_cycle=self.cycles;return}if kind==5{self.io[0x203]|=0x20;return}if read{let now=self.rtc_bus_regs();self.rtc_out=match kind{1=>self.rtc_control as u64,2=>now.iter().enumerate().fold(0,|a,(i,&b)|a|((b as u64)<<(i*8))),3=>now[4..7].iter().enumerate().fold(0,|a,(i,&b)|a|((b as u64)<<(i*8))),_=>u64::MAX};self.rtc_out_bits=match kind{1=>8,2=>56,3=>24,_=>8};self.rtc_expect=0;if kind==1{self.rtc_control&=0x7f}}}
    fn rtc_set_control(&mut self,new:u8){let old=self.rtc_control;let mut now=self.rtc_now_regs();if old&0x40!=new&0x40{let pm=now[4]&0x80;let mut h=Self::unbcd(now[4]&0x3f);if new&0x40!=0{h=h%12+if pm!=0{12}else{0}}else{h%=12}now[4]=Self::bcd(h)|pm}self.rtc_regs=now;self.rtc_control=new&0x6a;self.rtc_set_cycle=self.cycles;self.rtc_irq_minute=self.rtc_minute_key()}
    fn rtc_finish_write(&mut self){match self.rtc_kind{1=>self.rtc_set_control(self.rtc_in as u8),2=>{for i in 0..7{self.rtc_regs[i]=(self.rtc_in>>(i*8))as u8}self.rtc_set_cycle=self.cycles},3=>{let now=self.rtc_now_regs();self.rtc_regs=now;for i in 0..3{self.rtc_regs[i+4]=(self.rtc_in>>(i*8))as u8}self.rtc_set_cycle=self.cycles},_=>{}}self.rtc_expect=0;self.rtc_irq_minute=self.rtc_minute_key()}
    fn rtc_gpio_edge(&mut self,old:u8,new:u8){if !self.has_rtc{return}let old_cs=old&4!=0;let cs=new&4!=0;if !old_cs&&cs{self.rtc_cmd=0;self.rtc_cmd_bits=0;self.rtc_out=0;self.rtc_out_bits=0;self.rtc_in=0;self.rtc_in_bits=0;self.rtc_expect=0;self.rtc_sio=0}if !cs{self.rtc_cmd_bits=0;self.rtc_out_bits=0;return}let rising=old&1==0&&new&1!=0;let falling=old&1!=0&&new&1==0;if rising&&self.gpio_dir&2!=0{let bit=(new>>1)&1;if self.rtc_cmd_bits<8{self.rtc_cmd|=bit<<self.rtc_cmd_bits;self.rtc_cmd_bits+=1;if self.rtc_cmd_bits==8{self.rtc_start_command(self.rtc_cmd)}}else if self.rtc_expect!=0{self.rtc_in|=(bit as u64)<<self.rtc_in_bits;self.rtc_in_bits+=1;if self.rtc_in_bits==self.rtc_expect*8{self.rtc_finish_write()}}}if falling&&self.gpio_dir&2==0{if self.rtc_out_bits!=0{self.rtc_sio=self.rtc_out as u8&1;self.rtc_out>>=1;self.rtc_out_bits-=1}else{self.rtc_sio=1}}}
    fn solar_gpio_edge(&mut self,old:u8,new:u8){if !self.has_solar{return}if self.gpio_dir&2!=0&&new&2!=0{self.solar_count=0}else if self.gpio_dir&1!=0&&new&2==0&&old&1==0&&new&1!=0{self.solar_count=self.solar_count.saturating_add(1).min(256)}}
    fn gyro_gpio_edge(&mut self,old:u8,new:u8){if self.has_gyro{if self.gpio_dir&1!=0&&old&1!=0&&new&1==0{self.gyro_bits=16}if self.gpio_dir&2!=0&&old&2==0&&new&2!=0&&self.gyro_bits!=0{self.gyro_bits-=1}}if self.has_rumble{self.rumble_on=self.gpio_dir&8!=0&&new&8!=0}}
    fn cartridge_gpio_edge(&mut self,old:u8,new:u8){self.solar_gpio_edge(old,new);self.gyro_gpio_edge(old,new);self.rtc_gpio_edge(old,new)}
    fn gpio_read8(&self,a:u32)->Option<u8>{let o=self.gpio_off(a)?;if self.gpio_ctrl&1==0{return None}Some(match o{0xc4=>(self.gpio_data&self.gpio_dir&15)|if self.has_rtc&&self.gpio_dir&2==0{self.rtc_sio<<1}else{0}|if self.has_solar&&self.gpio_dir&8==0&&self.solar_count>=0x80{8}else{0}|if self.has_gyro&&self.gpio_dir&4==0&&self.gyro_bits!=0&&(0x06c0>>(self.gyro_bits-1))&1!=0{4}else{0},0xc6=>self.gpio_dir&15,0xc8=>self.gpio_ctrl&1,_=>0})}
    fn gpio_write16(&mut self,a:u32,v:u16)->bool{let Some(o)=self.gpio_off(a&!1)else{return false};match o{0xc4=>{let old=self.gpio_data&self.gpio_dir;self.gpio_data=v as u8&15;let new=self.gpio_data&self.gpio_dir;self.cartridge_gpio_edge(old,new)},0xc6=>{let old=self.gpio_data&self.gpio_dir;self.gpio_dir=v as u8&15;let new=self.gpio_data&self.gpio_dir;self.cartridge_gpio_edge(old,new)},0xc8=>self.gpio_ctrl=v as u8&1,_=>return false}true}
    fn io16_raw(&self,i:usize)->u16{u16::from_le_bytes([self.io[i],self.io[i+1]])}
    fn io32_raw(&self,i:usize)->u32{u32::from_le_bytes(self.io[i..i+4].try_into().unwrap())}
    fn rcnt_value(&self)->u16{let raw=self.io16_raw(0x134);if raw&0xc000==0x8000{let dir=(raw>>4)&15;let data=(raw&15&dir)|(!dir&15);(raw&!15)|data}else if raw&0x8000==0{match self.io[0x129]&0x30{0x20=>(raw&!1)|if self.sio_end==0{1}else{0},0x30=>raw|1,_=>raw}}else{raw}}
    fn write_rcnt(&mut self,v:u16){let old=self.rcnt_value();self.io[0x134]=v as u8;self.io[0x135]=(v>>8)as u8&0xc1;let new=self.rcnt_value();if new&0xc000==0x8000&&new&0x0100!=0&&old&4!=0&&new&4==0{self.io[0x202]|=0x80}if new&0x8000!=0{self.sio_end=0}}
    fn read8(&self, a:u32)->u8 {if a>>24==4{let i=(a&0x00ff_ffff)as usize;let sio_mode=self.io[0x129]&0x30;if sio_mode==0x30&&i==0x128{return(self.io[i]&0xdf)|0x20}if matches!(sio_mode,0|0x30)&&i==0x12b{return 0}if i==0x134{match sio_mode{0x20=>return(self.io[i]&!1)|if self.sio_end==0{1}else{0},0x30=>return self.io[i]|1,_=>{}}}match i{0x86..=0x87|0x8a..=0x8b|0x136..=0x137|0x142..=0x143|0x15a..=0x15b|0x206..=0x207|0x20a..=0x20b|0x301..=0x303=>return 0,0x62|0x68=>return self.io[i]&0xc0,0x64 if self.io[0x65]&0x80==0=>return 0,0x65 if self.io[0x65]&0x80==0=>return self.io[i]&0x40,0x6c=>return 0,0x6d=>return self.io[i]&0x40,0x72|0x74|0x78=>return 0,0x73=>return self.io[i]&0xe0,0x75=>return self.io[i]&0x40,0x102=>return self.io[i]&0xc3,_=>{}}}match a>>24 {
        0x00 =>if a>=0x4000{(self.open_bus>>((a&3)*8))as u8}else if self.bios_hle||self.r[15]<0x4000{BIOS[a as usize]}else{(self.bios_latch>>((a&3)*8))as u8},
        0x02 =>if self.memctl&1!=0{(self.open_bus>>((a&3)*8))as u8}else if self.memctl&0x20!=0{self.ewram[(a as usize)&0x3ffff]}else{self.iwram[(a as usize)&0x7fff]}, 0x03=>if self.memctl&1!=0{(self.open_bus>>((a&3)*8))as u8}else{self.iwram[(a as usize)&0x7fff]},
        0x04=>{let raw=(a&0x00ff_ffff)as usize;if (raw&0xffff)&!3==0x800{return(self.memctl>>((a&3)*8))as u8}if raw>=0x400{return(self.open_bus>>((a&3)*8))as u8}let i=raw;if matches!(i,0x4c..=0x4f|0x54..=0x57){return 0}if(0x10..=0x47).contains(&i){return(self.open_bus>>((a&3)*8))as u8}let f=i&!3;if matches!(f,0x58|0x5c|0x8c|0xa8|0xac|0x12c|0x138|0x13c)||(0xe0..=0xfc).contains(&f)||(0x110..=0x11c).contains(&f)||(0x144..=0x14c).contains(&f)||(0x15c..=0x1fc).contains(&f)||(0x20c..=0x2fc).contains(&f)||(0x304..=0x3fc).contains(&f){return(self.open_bus>>((a&3)*8))as u8}if(0xa0..0xa8).contains(&i){return(self.open_bus>>((a&3)*8))as u8}if(0xb0..0xe0).contains(&i){let q=(i-0xb0)%12;if q<8{return(self.open_bus>>((a&3)*8))as u8}if q<10{return 0}}let line=if self.scanline_override!=0xff{self.scanline_override}else if self.in_vblank{160}else{((self.cycles%FRAME_CYCLES)/1232)as u8};if(0x100..0x110).contains(&i)&&i%4<2{let v=self.timer_value((i-0x100)/4);if i%4==0{v as u8}else{(v>>8)as u8}}else{match i{6=>line,7=>0,0x90..=0x9f=>{let bank=((self.io[0x70]>>6)&1)^1;self.wave_ram[bank as usize*16+i-0x90]},0x88=>self.io[0x88]&0xfe,0x89=>self.io[0x89]&0xc3,0x84=>self.io[0x84]&0x80|(self.psg_active[0]as u8)|((self.psg_active[1]as u8)<<1)|((self.wave_active as u8)<<2)|((self.noise_active as u8)<<3),4=>{let dot=(self.cycles%1232)as u16;let cmp=self.io[5];(self.io[4]&0xf8)|if (160..227).contains(&line){1}else{0}|if self.in_hblank||dot>=1006{2}else{0}|if line==cmp{4}else{0}},_=>self.io.get(i).copied().unwrap_or(0)}}}, 0x05=>self.palette[(a as usize)&0x3ff],
        0x06=>self.vram[Self::map_vram(a)], 0x07=>self.oam[(a as usize)&0x3ff],
        0x08..=0x0d=>if let Some(v)=self.gpio_read8(a){v}else if self.save_kind==2&&self.is_eeprom_addr(a){if self.cycles>=self.eeprom_busy{1}else{0}}else{let o=(a as usize)&0x01ff_ffff;if o<self.rom_len{self.rom[o]}else if self.rom_len!=0&&self.rom[0xac]==b'F'{self.rom[o%self.rom_len]}else{let h=((a>>1)&0xffff)as u16;(h>>((a&1)*8))as u8}},
        0x0e|0x0f=>{if matches!(self.save_kind,1|3)&&matches!(self.r[15]>>24,0x08..=0x0f){return(self.open_bus>>((a&3)*8))as u8}let t=a&0x00ff_ff00;if self.has_tilt{match t{0x008200=>return 0x92,0x008300=>return if self.tilt_stage==1{0x03}else{0x83},0x008400=>return 0xa0,0x008500=>return 0x03,_=>{}}}let q=(a as usize)&0xffff;if self.save_kind==2{0xff}else if self.save_kind==1&&self.flash_id{match q{0=>if self.flash_1m{0xc2}else{0x32},1=>if self.flash_1m{0x09}else{0x1b},_=>0xff}}else if self.save_kind==1{self.sram[self.flash_bank*0x10000+q]}else if self.save_kind==3{self.sram[q&0x7fff]}else{0xff}}, _=>(self.open_bus>>((a&3)*8))as u8 }
    }
    fn read16(&self,a:u32)->u16 {if a==0x0400_0134{self.rcnt_value()}else if self.save_kind==2&&self.is_eeprom_addr(a){self.read8(a)as u16}else if matches!(a>>24,0x0e|0x0f){let b=self.read8(a);u16::from_le_bytes([b,b])}else{u16::from_le_bytes([self.read8(a),self.read8(a+1)])}}
    fn read32(&self,a:u32)->u32 {if a&!3==0x0400_0134{(self.rcnt_value()as u32).rotate_right((a&3)*8)}else if self.save_kind==2&&self.is_eeprom_addr(a){let b=self.read8(a)as u32;b|(b<<16)}else if matches!(a>>24,0x0e|0x0f){let b=self.read8(a)as u32;b*0x0101_0101}else{let b=a&!3;let v=u32::from_le_bytes([self.read8(b),self.read8(b+1),self.read8(b+2),self.read8(b+3)]);v.rotate_right((a&3)*8)}}
    fn data_read_effect(&mut self,a:u32,len:u32){let end=a.saturating_add(len-1);if a<=0x0400_0153&&end>=0x0400_0150{self.io[0x158]&=!8}if self.io[0x129]&0x30==0x30&&a<=0x0400_0129&&end>=0x0400_0128{self.io[0x128]&=!0x40}}
    fn data_read8(&mut self,a:u32)->u8{let v=if a&!1==0x0400_0134{(self.rcnt_value()>>((a&1)*8))as u8}else{self.read8(a)};self.data_read_effect(a,1);self.open_bus=v as u32;v}
    fn data_read16(&mut self,a:u32)->u16{let v=self.read16(a);self.data_read_effect(a,2);self.open_bus=v as u32;v}
    fn data_read32(&mut self,a:u32)->u32{let v=self.read32(a);self.data_read_effect(a&!3,4);self.open_bus=v;v}
    fn load16(&mut self,a:u32)->u32{let v=(self.data_read16(a&!1)as u32).rotate_right((a&1)*8);self.open_bus=v;v}
    fn load16s(&mut self,a:u32)->u32{let v=if a&1!=0{self.data_read8(a)as i8 as i32 as u32}else{self.data_read16(a)as i16 as i32 as u32};self.open_bus=v;v}
    fn write8(&mut self,a:u32,v:u8){let old_vcount=if matches!(a,0x0400_0004|0x0400_0005){self.vcount_irq_active()}else{false};let sio_mode=self.io[0x129]&0x30;if matches!(sio_mode,0|0x30)&&a==0x0400_012b{return}if sio_mode==0x30&&a==0x0400_012a{let fresh=self.io[0x128]&0x10==0;self.io[0x12a]=v;self.io[0x128]|=0x10;self.start_uart_send();if fresh&&self.io[0x128]&0x10!=0&&self.io[0x129]&0x40!=0{self.io[0x202]|=0x80}return}let sound_was_on=self.io[0x84]&0x80!=0;if a==0x0400_0205{self.io[0x205]=v&0x5f;return}if a==0x0400_0140{self.io[0x140]=(self.io[0x140]&7&!(v&7))|(v&0x40);return}if a==0x0400_0141{self.io[0x141]=0;return}if a==0x0400_0158{self.io[0x158]=(self.io[0x158]&0x0a)|(v&0x30);return}if a==0x0400_0159{self.io[0x159]=0;return}if(0x0400_0154..=0x0400_0157).contains(&a){self.io[0x158]|=2}if a==0x0400_0128&&self.io[0x129]&0x30==0x30{self.io[0x128]=(self.io[0x128]&0x70)|(v&0x8f);self.start_uart_send();return}if a==0x0400_0084&&v&0x80==0{self.power_off_psg()}if a>>24==4&&(0x60..=0x81).contains(&((a&0x00ff_ffff)as usize))&&self.io[0x84]&0x80==0{return}if matches!(a,0x0400_0065|0x0400_006d|0x0400_0075|0x0400_007d)&&v&0x80!=0&&!self.psg_active[0]&&!self.psg_active[1]&&!self.wave_active&&!self.noise_active{let start=self.frame_deadline.saturating_sub(FRAME_CYCLES);let elapsed=self.cycles.saturating_sub(start).min(FRAME_CYCLES);let samples=if self.frame_no==0{2048}else{(self.audio_phase+FRAME_CYCLES*32768)/16_777_216};self.irq_cb=(elapsed*samples/FRAME_CYCLES)as u32+match a{0x0400_0065|0x0400_006d=>6,0x0400_007d=>26,_=>0}}let v=match a{0x0400_0073=>v&0xe0,0x0400_0078=>v&0x3f,_=>v};let v=if a==0x0400_0000&&self.r[15]>=0x4000{(v&!8)|(self.io[0]&8)}else{v};match a>>24 {
        0x02=>if self.memctl&1==0{if self.memctl&0x20!=0{self.ewram[(a as usize)&0x3ffff]=v}else{self.iwram[(a as usize)&0x7fff]=v}}, 0x03=>if self.memctl&1==0{self.iwram[(a as usize)&0x7fff]=v},
        0x04=>{let raw=(a&0x00ff_ffff)as usize;if (raw&0xffff)&!3==0x800{let s=(a&3)*8;self.memctl=(self.memctl&!(0xff<<s))|((v as u32)<<s);self.memctl&=0xff00_002f;return}if raw>=0x400{return}let i=raw;if i<self.io.len(){let old=self.io[i];if i==0&&(old^v)&0x80!=0{let line=((self.cycles%FRAME_CYCLES)/1232)as u8;if old&0x80!=0{self.blank_prefix=if line<160{line}else{0}}else if line<160{self.blank_suffix=line;self.preblank_dispcnt=old}}if i==0x83{if(old^v)&4!=0{self.select_fifo_timer(0,((v>>2)&1)as usize)}if(old^v)&0x40!=0{self.select_fifo_timer(1,((v>>6)&1)as usize)}}if(0x100..0x110).contains(&i)&&i%4<3{self.update_timers()}if(0x102..0x108).contains(&i)&&i%4==2{let n=(i-0x102)/4;let clock_mask=if n==0{3}else{7};if(old^v)&(0x80|clock_mask)!=0{let sc=self.io16_raw(0x82);if(sc>>10)&1==n as u16{self.fifo_phase[0]=0}if(sc>>14)&1==n as u16{self.fifo_phase[1]=0}}}let stopped=if(0x102..0x110).contains(&i)&&i%4==2&&old&0x80!=0{let n=(i-0x102)/4;let clock_mask=if n==0{3}else{7};if v&0x80==0||(old^v)&clock_mask!=0{{let delay=2;let(value,events)=self.timer_snapshot_after(n,delay);Some((n,value,events,delay))}}else{None}}else{None};if i<2{self.last_dispcnt_pc=self.r[15];self.dispcnt_writes+=1}if i>=0xb3&&i<=0xd7&&(i-0xb3)%12==0{let ch=(i-0xb3)/12;self.dma_src_writes[ch]+=1;self.dma_src_pc[ch]=self.r[15]}if(0x90..=0x9f).contains(&i){let bank=((self.io[0x70]>>6)&1)^1;self.wave_ram[bank as usize*16+i-0x90]=v}if i==0x202||i==0x203{self.io[i]&=!v}else if i!=0x130&&i!=0x131&&i!=0x301&&!((0x103..0x110).contains(&i)&&i%4==3){self.io[i]=v;if i==2{self.io[i]&=1}if i==3{self.io[i]=0}if i==4{self.io[i]&=0x38}if matches!(i,8|10|12|14){self.io[i]&=0xcf}if matches!(i,9|11){self.io[i]&=0xdf}if matches!(i,0x48|0x49|0x4a|0x4b){self.io[i]&=0x3f}if i==0x51{self.io[i]&=0x3f}if matches!(i,0x52|0x53){self.io[i]&=0x1f}if i==0x54{self.io[i]&=0x1f}if i==0x55{self.io[i]=0}if(0x102..0x110).contains(&i)&&i%4==2{self.io[i]&=0xc7}if i==0x88{self.io[i]&=0xfe}if i==0x89{self.io[i]&=0xc3}if i==0x80{self.io[i]&=0x77}if i==0x82{self.io[i]&=0x0f}if i==0x84{self.io[i]&=0x80}if i==0x85{self.io[i]=0}if i==0x60{self.io[i]&=0x7f}if matches!(i,0x65|0x6d|0x75){self.io[i]&=0xc7}if i==0x70{self.io[i]&=0xe0}if i==0x7d{self.io[i]&=0xc0}if matches!(i,0x61|0x66|0x67|0x6a|0x6b|0x6e|0x6f|0x71|0x76|0x77|0x7a|0x7b|0x7e|0x7f){self.io[i]=0}if i==0x128{self.io[i]=(self.io[i]&0x8b)|4}if i==0x129{self.io[i]&=0x7f}if i==0x133{self.io[i]&=0xc3}if i==0x135{self.io[i]&=0xc1}if i==0x201{self.io[i]&=0x3f}if i==0x205{self.io[i]&=0x7f}if i==0x208{self.io[i]&=1}if i==0x209{self.io[i]=0}if i==0x300{self.io[i]=(old|v)&1}if(0xb0..0xe0).contains(&i){let ch=(i-0xb0)/12;let q=(i-0xb0)%12;match q{3=>self.io[i]&=if ch==0{7}else{15},7=>self.io[i]&=if ch==3{15}else{7},9 if ch<3=>self.io[i]&=0x3f,10=>self.io[i]&=0xe0,11 if ch<3=>self.io[i]&=0xf7,_=>{}}}}if matches!(i,0x134|0x135)&&self.io[0x135]&0x80!=0{self.sio_end=0}if matches!(i,0x128|0x129){if self.io[0x129]&0x30==0x20{self.io[0x128]&=0x83}else if self.io[0x129]&0x30!=0x30{self.io[0x128]=(self.io[0x128]&0x8b)|4}if self.io[0x135]&0x80==0&&self.io[0x129]&0x30==0x20{if i==0x129&&old&0x30!=0x20{self.sio_end=0}if i==0x128&&(old&0x80==0||self.sio_end==0)&&self.io[0x128]&0x84==0x80{self.sio_send=self.io16_raw(0x12a);self.io[0x120..0x128].fill(0xff);let baud=[1748u64,437,291,146][(self.io[0x128]&3)as usize];self.sio_end=self.cycles+18*baud}else if i==0x128&&self.io[0x128]&0x80==0{self.sio_end=0}}else if self.io[0x135]&0x80==0&&self.io[0x129]&0x20==0{if i==0x129&&old&0x20!=0{self.sio_end=0}if i==0x128&&(old&0x80==0||self.sio_end==0)&&self.io[0x128]&0x81==0x81{let bits=if self.io[0x129]&0x10!=0{32}else{8};let div=if self.io[0x128]&2!=0{8}else{64};self.sio_end=self.cycles+bits*div}else if i==0x128&&self.io[0x128]&0x80==0{self.sio_end=0}}else{self.sio_end=0}}if i==0x301{self.halted=true;if v&0x80!=0{self.halt_mask=0x3080;self.halt_intr=true;self.halt_stop=true}else{self.halt_intr=false;self.halt_stop=false}}if i==0x60&&old&8!=0&&v&8==0&&self.psg_sweep_neg{self.psg_active[0]=false}if i==0x63&&v&0xf8==0{self.psg_active[0]=false}if i==0x69&&v&0xf8==0{self.psg_active[1]=false}if i==0x70&&v&0x80==0{self.wave_active=false}if i==0x79&&v&0xf8==0{self.noise_active=false}if i==0x62{self.psg_length[0]=64-(self.io[i]&63)as u16}if i==0x68{self.psg_length[1]=64-(self.io[i]&63)as u16}if i==0x72{self.psg_length[2]=256-self.io[i]as u16}if i==0x78{self.psg_length[3]=64-(self.io[i]&63)as u16}if i==0x84&&v&0x80==0{self.psg_active=[false;2];self.wave_active=false;self.noise_active=false;self.io[0x60..0x82].fill(0)}if(i==0x65||i==0x6d)&&v&0x80!=0{let q=if i==0x65{0}else{1};let duty=[1u64,2,4,6][((self.read16(0x0400_0062+q as u32*6)>>6)&3)as usize];self.psg_phase[q]=duty<<29;self.psg_active[q]=self.io[0x63+q*6]&0xf8!=0;self.psg_env_vol[q]=self.io[0x63+q*6]>>4;self.psg_env_count[q]=0;if self.psg_length[q]==0{self.psg_length[q]=64}if q==0{self.psg_sweep_freq=self.read16(0x0400_0064)&0x7ff;self.psg_sweep_count=0;self.psg_sweep_neg=false;let sw=self.io[0x60];let shift=sw&7;if sw>>4&7!=0&&shift!=0&&sw&8==0&&self.psg_sweep_freq+(self.psg_sweep_freq>>shift)>0x7ff{self.psg_active[0]=false}}self.io[i]&=!0x80}if i==0x75&&v&0x80!=0{self.wave_phase=0;self.wave_active=self.io[0x70]&0x80!=0;if self.psg_length[2]==0{self.psg_length[2]=256}self.io[i]&=!0x80}if i==0x7d&&v&0x80!=0{self.noise_phase=0;self.noise_lfsr=if self.io[0x7c]&8!=0{0x40}else{0x4000};self.noise_output=false;self.noise_active=self.io[0x79]&0xf8!=0;self.psg_env_vol[3]=self.io[0x79]>>4;self.psg_env_count[3]=0;if self.psg_length[3]==0{self.psg_length[3]=64}self.io[i]&=!0x80}if i==0x83{if v&8!=0{self.fifo_a.clear();self.fifo_hold[0]=0;self.io[i]&=!8}if v&0x80!=0{self.fifo_b.clear();self.fifo_hold[1]=0;self.io[i]&=!0x80}if self.io[0x84]&0x80!=0{if v&8!=0{self.refill_sound_fifo(0x0400_00a0)}if v&0x80!=0{self.refill_sound_fifo(0x0400_00a4)}}}if(0x100..0x110).contains(&i){let n=(i-0x100)/4;let q=i%4;if q<2{self.timer_reload[n]=u16::from_le_bytes([self.io[0x100+n*4],self.io[0x101+n*4]]);if self.io[0x102+n*4]&0x80==0{self.timer_base[n]=self.timer_reload[n]}}else if q==2{if let Some((_,value,events,delay))=stopped{self.timer_base[n]=value;self.timer_start[n]=if self.io[0x102+n*4]&4!=0&&n>0{self.timer_snapshot_after(n-1,delay).1}else{self.cycles.saturating_add(delay)};self.timer_total[n]=events;self.timer_seen[n]=events}if old&0x80==0&&v&0x80!=0{self.timer_base[n]=self.timer_reload[n];self.timer_start[n]=if v&4!=0&&n>0{self.timer_overflows(n-1)}else{self.cycles.saturating_add(3)};self.timer_seen[n]=self.timer_total[n]}}}if(0xa0..=0xa3).contains(&i){if self.fifo_a.len()<32{self.fifo_a.push_back(v as i8)}}else if(0xa4..=0xa7).contains(&i){if self.fifo_b.len()<32{self.fifo_b.push_back(v as i8)}}if i>=0xbb&&i<=0xdf&&(i-0xbb)%12==0&&old&0x80==0&&v&0x80!=0{let ch=(i-0xbb)/12;let base=0xb0+ch*12;self.dma_src_cur[ch]=u32::from_le_bytes(self.io[base..base+4].try_into().unwrap());self.dma_dst_cur[ch]=u32::from_le_bytes(self.io[base+4..base+8].try_into().unwrap());self.run_dma(ch,0);self.service_pending_sound_dma(ch)}}},
        0x05=>{let i=(a as usize)&0x3fe;self.palette[i]=v;self.palette[i+1]=v},0x06=>{let i=Self::map_vram(a)&!1;let mode=self.io[0]&7;let obj=if mode>=3{0x14000}else{0x10000};if i<obj{self.vram[i]=v;self.vram[i+1]=v}},
        0x07=>{},0x0e|0x0f=>if self.has_tilt&&a&0x00ff_ff00==0x008000&&v==0x55{self.tilt_stage=1}else if self.has_tilt&&a&0x00ff_ff00==0x008100&&v==0xaa&&self.tilt_stage==1{self.tilt_stage=0}else if self.save_kind==1{self.write_save(a,v)}else if self.save_kind==3{self.sram[(a as usize)&0x7fff]=v},_=>{} }if a==0x0400_0084&&!sound_was_on&&v&0x80!=0{self.service_pending_sound_dma(1);self.service_pending_sound_dma(2)}if matches!(a,0x0400_0004|0x0400_0005){self.update_vcount_irq(old_vcount)}if matches!(a,0x0400_0132|0x0400_0133|0x0400_0203){self.update_key_irq()}if matches!(a,0x0400_0128|0x0400_0129){self.start_uart_send()}
    }
    fn data_write8(&mut self,a:u32,v:u8){if a&!1==0x0400_0134{let mut raw=self.io16_raw(0x134);if a&1==0{raw=(raw&0xff00)|v as u16}else{raw=(raw&0x00ff)|((v as u16)<<8)}self.write_rcnt(raw)}else{self.write8(a,v)}}
    fn write_save(&mut self,a:u32,v:u8){let q=(a as usize)&0xffff;if self.flash_1m&&q==0x5555&&v==0xf0&&self.flash_stage!=3{self.flash_id=false;self.flash_stage=0;return}match self.flash_stage{0=>if q==0x5555&&v==0xaa{self.flash_stage=1},1=>self.flash_stage=if q==0x2aaa&&v==0x55{2}else{0},2=>{self.flash_stage=0;if q==0x5555{match v{0x90=>self.flash_id=true,0xf0=>self.flash_id=false,0xa0=>self.flash_stage=3,0x80=>self.flash_stage=4,0xb0 if self.flash_1m=>self.flash_stage=7,_=>{}}}},3=>{self.sram[self.flash_bank*0x10000+q]&=v;self.flash_stage=0},4=>self.flash_stage=if q==0x5555&&v==0xaa{5}else{0},5=>self.flash_stage=if q==0x2aaa&&v==0x55{6}else{0},6=>{if q==0x5555&&v==0x10{let size=if self.flash_1m{0x20000}else{0x10000};self.sram[..size].fill(0xff)}else if v==0x30&&q&0xfff==0{let base=self.flash_bank*0x10000+q;self.sram[base..base+0x1000].fill(0xff)}self.flash_stage=0},7=>{if q==0{self.flash_bank=(v as usize)&1}self.flash_stage=0},_=>self.flash_stage=0}}
    fn write16(&mut self,a:u32,v:u16){if matches!(a>>24,0x0e|0x0f){self.write8(a,v.rotate_right((a&1)*8)as u8);return}let a=a&!1;if a==0x0400_0004{let old=self.vcount_irq_active();self.io[4]=v as u8&0x38;self.io[5]=(v>>8)as u8;self.update_vcount_irq(old);return}if a==0x0400_0128{self.write8(a+1,(v>>8)as u8);self.write8(a,v as u8);return}if a==0x0400_0132{let b=v.to_le_bytes();self.io[0x132]=b[0];self.io[0x133]=b[1]&0xc3;self.update_key_irq();return}if a==0x0400_0134{self.write_rcnt(v);return}if self.gpio_write16(a,v){return}let b=v.to_le_bytes();match a>>24{0x05=>{let i=(a as usize)&0x3fe;self.palette[i]=b[0];self.palette[i+1]=b[1]},0x06=>{let i=Self::map_vram(a)&!1;self.vram[i]=b[0];self.vram[i+1]=b[1]},0x07=>{let i=(a as usize)&0x3fe;self.oam[i]=b[0];self.oam[i+1]=b[1]},_=>{self.write8(a,b[0]);self.write8(a+1,b[1])}}}
    fn write32(&mut self,a:u32,v:u32){if matches!(a>>24,0x0e|0x0f){self.write8(a,v.rotate_right((a&3)*8)as u8);return}let a=a&!3;self.write16(a,v as u16);self.write16(a+2,(v>>16)as u16)}
    fn eeprom_dma(&mut self,src:u32,dst:u32,count:u32)->bool{if self.save_kind!=2{return false}if self.is_eeprom_addr(dst){if self.cycles<self.eeprom_busy{return true}let bits:Vec<u8>=(0..count).map(|i|(self.read16(src+i*2)&1)as u8).collect();let read=(count==9||count==17)&&bits[0..2]==[1,1]&&bits[count as usize-1]==0;let write=(count==73||count==81)&&bits[0..2]==[1,0]&&bits[count as usize-1]==0;if read||write{let frame_bits=if matches!(count,9|73){6}else{14};if self.eeprom_bits==0{self.eeprom_bits=frame_bits}else if self.eeprom_bits!=frame_bits{return true}}if read{let ab=count as usize-3;let mut a=0usize;for b in&bits[2..2+ab]{a=(a<<1)|*b as usize}self.eeprom_addr=(a*8)&0x1fff}else if write{let ab=count as usize-67;let mut a=0usize;for b in&bits[2..2+ab]{a=(a<<1)|*b as usize}let base=(a*8)&0x1fff;for j in 0..8{let mut v=0u8;for k in 0..8{v=(v<<1)|bits[2+ab+j*8+k]}self.sram[base+j]=v}self.eeprom_busy=self.cycles+108_368}true}else if self.is_eeprom_addr(src){for i in 0..count{let bit=if self.cycles<self.eeprom_busy||i<4{0}else{let q=(i-4)as usize;let v=self.sram[(self.eeprom_addr+q/8)&0x1fff];(v>>(7-q%8))&1};self.write16(dst+i*2,bit as u16)}true}else{false}}
    fn hblank_dma_write_blocked(&self,dst:u32)->bool{if self.read16(0x0400_0000)&0xa0!=0{return false}if dst>>24==7{return true}if dst>>24!=6{return false}let mode=self.io[0]&7;let obj=if mode>=3{0x14000}else{0x10000};Self::map_vram(dst)>=obj}
    fn run_dma(&mut self,ch:usize,timing:u16){
        let base=0xb0+ch*12;let ctl=u16::from_le_bytes([self.io[base+10],self.io[base+11]]);
        if ctl>>12&3!=timing||ctl&0x8000==0{return}
        if ch==3&&ctl&0x0800!=0{return}
        if ctl>>7&3==3{self.io[base+11]&=0x7f;return}
        let smask=if ch==0{0x07ff_ffff}else{0x0fff_ffff};let dmask=if ch==3{0x0fff_ffff}else{0x07ff_ffff};
        let mut src=self.dma_src_cur[ch]&smask;let orig_dst=u32::from_le_bytes(self.io[base+4..base+8].try_into().unwrap())&dmask;let mut dst=self.dma_dst_cur[ch]&dmask;
        let fifo=timing==3&&matches!(ch,1|2);
        let raw=u16::from_le_bytes([self.io[base+8],self.io[base+9]])as u32;let count=if fifo{4}else if raw==0{if ch==3{0x10000}else{0x4000}}else{raw};
        let word=fifo||ctl&0x0400!=0;if word{src&=!3;dst&=!3}else{src&=!1;dst&=!1}
        let both_gamepak=matches!(src>>24,0x08..=0x0f)&&matches!(dst>>24,0x08..=0x0f);
        let dma_start=self.cycles;let busy_before=self.eeprom_busy;
        if ch==3&&!word&&(ctl>>7)&3==0&&(ctl>>5)&3==0&&self.eeprom_dma(src,dst,count){for i in 0..count{let seq=i!=0;self.cycles+=self.data_cycles_seq(src+i*2,false,seq)+self.data_cycles_seq(dst+i*2,false,seq)}self.cycles+=if both_gamepak{4}else{2};if self.eeprom_busy!=busy_before{self.eeprom_busy+=self.cycles-dma_start}self.dma_src_cur[ch]=src.wrapping_add(count*2)&smask;self.dma_dst_cur[ch]=dst.wrapping_add(count*2)&dmask;if ctl&0x4000!=0{let bit=8+ch;self.io[0x202+bit/8]|=1<<(bit&7)}if timing==0||ctl&0x0200==0{self.io[base+11]&=0x7f}return}
        let step=if word{4}else{2};let sm=(ctl>>7)&3;let dm=if fifo{2}else{(ctl>>5)&3};
        for i in 0..count{
            let src_seq=i!=0&&matches!(sm,0|3);
            let dst_seq=i!=0&&matches!(dm,0|3);
            self.cycles+=self.data_cycles_seq(src,word,src_seq)+self.data_cycles_seq(dst,word,dst_seq);
            let blocked=timing==2&&self.hblank_dma_write_blocked(dst)||matches!(dst>>24,0x0e|0x0f);let blocked_src=matches!(src>>24,0x0e|0x0f);if word{let v=if blocked_src{self.open_bus}else{self.data_read32(src)};if !blocked{self.write32(dst,v)}}else{let v=if blocked_src{(self.open_bus>>((src&2)*8))as u16}else{self.data_read16(src)};if !blocked{self.write16(dst,v)}}
            src=match sm{0|3=>src.wrapping_add(step),1=>src.wrapping_sub(step),_=>src}&smask;
            dst=match dm{0|3=>dst.wrapping_add(step),1=>dst.wrapping_sub(step),_=>dst}&dmask;
        }
        self.cycles+=if both_gamepak{4}else{2};
        self.dma_src_cur[ch]=src;self.dma_dst_cur[ch]=if dm==3{orig_dst}else{dst};
        if ctl&0x4000!=0{let bit=8+ch;self.io[0x202+bit/8]|=1<<(bit&7)}
        if timing==0||ctl&0x0200==0{self.io[base+11]&=0x7f}
    }
    fn refill_sound_fifo(&mut self,_addr:u32){}
    fn request_sound_fifo(&mut self,addr:u32){for ch in 1..=2{let base=0xb0+ch*12;let dst=u32::from_le_bytes(self.io[base+4..base+8].try_into().unwrap());if dst&!3==addr{self.run_dma(ch,3);let pending=if addr==0x0400_00a0{self.fifo_a.len()<=16}else{self.fifo_b.len()<=16};if !pending{break}}}}
    fn service_pending_sound_dma(&mut self,_ch:usize){}
    fn pop_sound_fifo(&mut self,q:usize){if q==0{self.fifo_hold[0]=self.fifo_a.pop_front().unwrap_or(0);if self.fifo_a.len()<=16{self.request_sound_fifo(0x0400_00a0);self.hardware_irq()}}else{self.fifo_hold[1]=self.fifo_b.pop_front().unwrap_or(0);if self.fifo_b.len()<=16{self.request_sound_fifo(0x0400_00a4);self.hardware_irq()}}}
    fn bios_sin(a:u8)->i32{let p=0x88c+a as usize*2;i16::from_le_bytes([BIOS[p],BIOS[p+1]])as i32}
    fn bios_affine_div(v:i32,scale:i32)->i32{(v*2).wrapping_div(scale)}
    fn bios_atan(x:i32)->i32{let a=-(((x as i64*x as i64)>>14)as i32);let mut b=((0xa9i64*a as i64)>>14)as i32+0x390;for c in [0x91c,0xfb6,0x16aa,0x2081,0x3651,0xa2f9]{b=((b as i64*a as i64)>>14)as i32+c}((x as i64*b as i64)>>16)as i32}
    fn bios_sqrt(mut n:u32)->u32{let mut root=0u32;let mut bit=1u32<<30;while bit>n{bit>>=2}while bit!=0{if n>=root+bit{n-=root+bit;root=(root>>1)+bit}else{root>>=1}bit>>=2}root}
    fn bios_midi_freq(base:u32,key:u32,fine:u32)->u32{let pitch=key.wrapping_shl(8).wrapping_add(fine).wrapping_sub(180<<8)as i32;let mut oct=pitch/3072;let mut rem=pitch%3072;if rem<0{oct-=1;rem+=3072}let note=(rem>>8)as usize;let frac=(rem&255)as u32;let table=|n:usize|Self::raw_bios32(0x113c+n as u32*4);let lo=table(note);let mul=lo.wrapping_add(table(note+1).wrapping_sub(lo).wrapping_mul(frac)>>8);let v=((base as i32 as i64*mul as i32 as i64)>>16)as u32;if oct>=0{if oct>31{0}else{v.wrapping_shl(oct as u32)}}else{let n=oct.unsigned_abs();if n>31{0}else{v>>n}}}
    fn bios_copy_read(&mut self,a:u32,word:bool,block_word:bool)->u32{if word{self.data_read32(if block_word{a&!3}else{a})}else{self.load16(a)}}
    fn bios_intr_wait(&mut self,discard:bool,mask:u16){let mut flags=self.read16(0x0300_7ff8);if discard{flags&=!mask;self.write16(0x0300_7ff8,flags)}self.write16(0x0400_0208,1);if flags&mask!=0{self.write16(0x0300_7ff8,flags&!mask);self.halted=false;self.halt_intr=false;self.halt_stop=false}else{self.halt_mask=mask&self.read16(0x0400_0200);self.halt_intr=true;self.halt_stop=false;self.halted=true}}
    fn swi(&mut self, n:u8) {self.swi_jump=false;self.bios_hle=true;match n {
        0x00=>{let entry=if self.read8(0x0300_7ffa)!=0{0x0200_0000}else{0x0800_0000};self.iwram[0x7e00..].fill(0);self.set_cpsr_masked(0x1f,u32::MAX);self.r=[0;16];self.bank_sp[0]=0x0300_7f00;self.bank_sp[2]=0x0300_7fa0;self.bank_sp[3]=0x0300_7fe0;self.bank_lr[2]=0;self.bank_lr[3]=0;self.spsr[2]=0;self.spsr[3]=0;self.r[13]=self.bank_sp[0];self.r[14]=entry;self.r[15]=entry;self.halted=false;self.last_fetch_pc=u32::MAX;self.swi_jump=true},
        0x01=>{let f=self.r[0];if f&1!=0{self.ewram.fill(0)}if f&2!=0{self.iwram[..0x7e00].fill(0)}if f&4!=0{self.palette.fill(0)}if f&8!=0{self.vram.fill(0)}if f&16!=0{self.oam.fill(0)}
            self.io[0x120]=0;self.io[0x121]=0;
            if f&32!=0{self.io[0x120..0x12c].fill(0);self.io[0x134]=0;self.io[0x135]=0x80;self.io[0x140..0x15c].fill(0);self.sio_end=0;self.sio_send=0}
            if f&64!=0{self.io[0x60..0xa8].fill(0);self.io[0x89]=2;self.clear_sound_state()}
            if f&128!=0{self.io[..0x60].fill(0);self.io[0xa8..0x120].fill(0);self.io[0x12c..0x134].fill(0);self.io[0x15c..].fill(0);self.timer_base=[0;4];self.timer_reload=[0;4];self.timer_start=[0;4];self.timer_seen=[0;4];self.timer_total=[0;4];self.dma_src_cur=[0;4];self.dma_dst_cur=[0;4];let k=((!self.keys)&0x03ff).to_le_bytes();self.io[0x130]=k[0];self.io[0x131]=k[1]}
            self.io[0]=0x80;self.io[1]=0},
        0x02=>{self.halted=true;self.halt_intr=false;self.halt_stop=false},
        0x03=>{self.halted=true;self.halt_mask=0x3080;self.halt_intr=true;self.halt_stop=true},
        0x04=>self.bios_intr_wait(self.r[0]!=0,self.r[1]as u16),
        0x05=>{self.r[0]=1;self.r[1]=1;self.bios_intr_wait(true,1)},
        0x06|0x07=>{let(a,b)=if n==0x07{(self.r[1]as i32,self.r[0]as i32)}else{(self.r[0]as i32,self.r[1]as i32)};if b==0{self.r[0]=0;self.r[1]=a as u32;self.r[3]=0}else{let q=a.wrapping_div(b);self.r[0]=q as u32;self.r[1]=a.wrapping_rem(b)as u32;self.r[3]=q.unsigned_abs()}},
        0x08=>self.r[0]=Self::bios_sqrt(self.r[0]),
        0x09=>self.r[0]=Self::bios_atan(self.r[0]as u16 as i16 as i32)as u32,
        0x0a=>{let x=self.r[0]as u16 as i16 as i32;let y=self.r[1]as u16 as i16 as i32;let a=if y==0{if x<0{0x8000}else{0}}else if x==0{if y<0{0xc000}else{0x4000}}else if x.unsigned_abs()>y.unsigned_abs(){let mut a=Self::bios_atan((((y as i64)<<14)/x as i64)as i32);if x<0{a+=0x8000}a}else{let mut a=0x4000-Self::bios_atan((((x as i64)<<14)/y as i64)as i32);if y<0{a+=0x8000}a};self.r[0]=(a as u16)as u32},
        0x0d=>self.r[0]=0xbaae_187f,
        0x0e=>{let mut s=self.r[0];let mut d=self.r[1];for _ in 0..self.r[2]{let tx=self.read32(s)as i32;let ty=self.read32(s+4)as i32;let x=self.read16(s+8)as i16 as i32;let y=self.read16(s+10)as i16 as i32;let sx=self.read16(s+12)as i16 as i32;let sy=self.read16(s+14)as i16 as i32;let a=(self.read16(s+16)>>8)as u8;if sx!=0&&sy!=0{let sn=Self::bios_sin(a);let cs=Self::bios_sin(a.wrapping_add(64));let pa=Self::bios_affine_div(cs,sx);let pb=Self::bios_affine_div(sn,sx);let pc=Self::bios_affine_div(-sn,sy);let pd=Self::bios_affine_div(cs,sy);self.write16(d,pa as u16);self.write16(d+2,pb as u16);self.write16(d+4,pc as u16);self.write16(d+6,pd as u16);self.write32(d+8,tx.wrapping_sub(pa*x+pb*y)as u32);self.write32(d+12,ty.wrapping_sub(pc*x+pd*y)as u32)}s+=20;d+=16}},
        0x0f=>{let mut s=self.r[0];let mut d=self.r[1];let stride=self.r[3];for _ in 0..self.r[2]{let sx=self.read16(s)as i16 as i32;let sy=self.read16(s+2)as i16 as i32;let a=(self.read16(s+4)>>8)as u8;if sx!=0&&sy!=0{let sn=Self::bios_sin(a);let cs=Self::bios_sin(a.wrapping_add(64));let pa=Self::bios_affine_div(cs,sx);let pb=Self::bios_affine_div(sn,sx);let pc=Self::bios_affine_div(-sn,sy);let pd=Self::bios_affine_div(cs,sy);self.write16(d,pa as u16);self.write16(d+stride,pb as u16);self.write16(d+stride*2,pc as u16);self.write16(d+stride*3,pd as u16)}s+=6;d+=stride*4}},
        0x0b|0x0c=>{let fast=n==0x0c;let ctl=self.r[2];let fill=ctl>>24&1!=0;let words=if fast{((ctl&0x1f_ffff)+7)&!7}else{ctl&0x1f_ffff};let word=fast||ctl>>26&1!=0;let step=if word{4}else{2};let mut src=self.r[0];let mut dst=self.r[1];let end=src as u64+words as u64*step as u64;if words==0||src>=0x4000&&(fill||end<=0x1_0000_0000){let held=if fill&&words!=0{self.bios_copy_read(src,word,false)}else{0};for _ in 0..words{let v=if fill{held}else{self.bios_copy_read(src,word,true)};if word{self.write32(dst,v)}else{self.write16(dst,v as u16)}if !fill{src=src.wrapping_add(step)}dst=dst.wrapping_add(step)}if !fast{self.r[0]=src;self.r[1]=dst}}},
        0x10=>{let s=self.r[0];let mut d=self.r[1];let info=self.r[2];let len=self.read16(info)as usize;let sw=self.read8(info+2)as usize;let dw=self.read8(info+3)as usize;let off=self.read32(info+4);if matches!(sw,1|2|4|8)&&matches!(dw,1|2|4|8|16|32){let mut acc=0u32;let mut bits=0usize;for i in 0..len{let byte=self.read8(s+i as u32);for p in(0..8).step_by(sw){let raw=(byte as u32>>p)&((1u32<<sw)-1);let mut v=raw;if raw!=0||off>>31!=0{v=v.wrapping_add(off&0x7fff_ffff)}acc|=(v&if dw==32{u32::MAX}else{(1u32<<dw)-1})<<bits;bits+=dw;if bits==32{self.write32(d,acc);d+=4;bits=0;acc=0}}}}},
        0x11|0x12=>{let mut s=self.r[0];let mut d=self.r[1];let len=(self.read32(s)>>8).min(0x0100_0000)as usize;s+=4;let mut out=Vec::with_capacity(len);while out.len()<len{let flags=self.read8(s);s+=1;for bit in(0..8).rev(){if out.len()>=len{break}if flags>>bit&1==0{out.push(self.read8(s));s+=1}else{let a=self.read8(s)as usize;let b=self.read8(s+1)as usize;s+=2;let count=(a>>4)+3;let back=((a&15)<<8|b)+1;for _ in 0..count{if out.len()>=len{break}let v=if n==0x12&&back==1&&out.len()&1!=0{self.read8(d+out.len()as u32-1)}else if back<=out.len(){out[out.len()-back]}else{self.read8(d.wrapping_add(out.len()as u32).wrapping_sub(back as u32))};out.push(v)}}}}if n==0x12{for q in out.chunks(2){self.write16(d,q[0]as u16|((q.get(1).copied().unwrap_or(0)as u16)<<8));d+=2}}else{for v in out{self.write8(d,v);d+=1}}},
        0x13=>{let s=self.r[0];let mut d=self.r[1];let h=self.read32(s);let len=(h>>8).min(0x0100_0000)as usize;let width=(h&15)as usize;let tree=s+5;let ts=self.read8(s+4)as u32;let mut bp=(tree+(ts+1)*2+3)&!3;let mut word=0u32;let mut left=0;let mut pos=0u32;let mut byte=0u8;let mut nib=false;let mut out=Vec::with_capacity(len);while out.len()<len{if left==0{word=self.read32(bp);bp+=4;left=32}let bit=word>>31;word<<=1;left-=1;let node=self.read8(tree+pos);let child=(pos&!1)+(((node&0x3f)as u32+1)*2)+bit;let leaf=if bit==0{node&0x80!=0}else{node&0x40!=0};if leaf{let v=self.read8(tree+child);if width==4{if nib{byte|=(v&15)<<4;out.push(byte);nib=false}else{byte=v&15;nib=true}}else{out.push(v)}pos=0}else{pos=child}}for q in out.chunks(4){let mut v=0;for(i,b)in q.iter().enumerate(){v|=(*b as u32)<<(i*8)}self.write32(d,v);d+=4}},
        0x14|0x15=>{let mut s=self.r[0];let mut d=self.r[1];let len=(self.read32(s)>>8).min(0x0100_0000)as usize;s+=4;let mut out=Vec::with_capacity(len);while out.len()<len{let f=self.read8(s);s+=1;if f&0x80!=0{let count=(f as usize&127)+3;let v=self.read8(s);s+=1;for _ in 0..count{if out.len()>=len{break}out.push(v)}}else{let count=(f as usize&127)+1;for _ in 0..count{if out.len()>=len{break}out.push(self.read8(s));s+=1}}}if n==0x15{for q in out.chunks(2){self.write16(d,q[0]as u16|((q.get(1).copied().unwrap_or(0)as u16)<<8));d+=2}}else{for v in out{self.write8(d,v);d+=1}}},
        0x16|0x17=>{let mut s=self.r[0]+4;let mut d=self.r[1];let len=(self.read32(self.r[0])>>8).min(0x0100_0000)as usize;let mut out=Vec::with_capacity(len);let mut v=0u8;for _ in 0..len{v=v.wrapping_add(self.read8(s));s+=1;out.push(v)}if n==0x17{for q in out.chunks(2){self.write16(d,q[0]as u16|((q.get(1).copied().unwrap_or(0)as u16)<<8));d+=2}}else{for v in out{self.write8(d,v);d+=1}}},
        0x18=>{let mut s=self.r[0]+4;let mut d=self.r[1];let len=(self.read32(self.r[0])>>8).min(0x0100_0000);let mut v=0u16;for _ in 0..len/2{v=v.wrapping_add(self.read16(s));s+=2;self.write16(d,v);d+=2}},
        0x19=>{let v=self.read16(0x0400_0088)&0xc000|if self.r[0]!=0{0x0200}else{0};self.write16(0x0400_0088,v)},
        0x1e=>{self.fifo_a.clear();self.fifo_b.clear();self.fifo_hold=[0;2]},
        0x1f=>{let a=self.r[0].wrapping_add(4);let base=if a<0x4000{Self::raw_bios32(a)}else{self.read32(a)};self.r[0]=Self::bios_midi_freq(base,self.r[1],self.r[2])},
        0x26=>{let cycles=self.cycles;let frame=self.frame_no;let phase=self.audio_phase;let deadline=self.frame_deadline;self.reset();self.cycles=cycles;self.rtc_set_cycle=cycles;self.frame_no=frame;self.audio_phase=phase;self.frame_deadline=deadline;self.swi_jump=true},
        0x27=>{self.halted=true;if self.r[2]&0x80!=0{self.halt_mask=0x3080;self.halt_intr=true;self.halt_stop=true}else{self.halt_intr=false;self.halt_stop=false}},
        _=>{}
    }self.bios_hle=false}
    fn cond(&self,c:u32)->bool {let n=self.cpsr>>31!=0;let z=self.cpsr>>30&1!=0;let carry=self.cpsr>>29&1!=0;let v=self.cpsr>>28&1!=0;match c{0=>z,1=>!z,2=>carry,3=>!carry,4=>n,5=>!n,6=>v,7=>!v,8=>carry&&!z,9=>!carry||z,10=>n==v,11=>n!=v,12=>!z&&n==v,13=>z||n!=v,14=>true,_=>false}}
    fn mode_bank(mode:u32)->usize{match mode&31{0x11=>1,0x12=>2,0x13=>3,0x17=>4,0x1b=>5,_=>0}}
    fn set_cpsr_masked(&mut self,v:u32,mask:u32){let old=Self::mode_bank(self.cpsr);let new=Self::mode_bank((self.cpsr&!mask)|(v&mask));if old!=new{if old==1{self.fiq_r8_12.copy_from_slice(&self.r[8..13]);self.r[8..13].copy_from_slice(&self.usr_r8_12)}else if new==1{self.usr_r8_12.copy_from_slice(&self.r[8..13]);self.r[8..13].copy_from_slice(&self.fiq_r8_12)}self.bank_sp[old]=self.r[13];self.bank_lr[old]=self.r[14];self.r[13]=self.bank_sp[new];self.r[14]=self.bank_lr[new]}self.cpsr=(self.cpsr&!mask)|(v&mask)}
    fn undefined_exception(&mut self,next:u32){let saved=self.cpsr;self.cycles+=1+if saved&0x20!=0{self.thumb_refill_cycle(next)}else{self.arm_refill_cycle(next)};self.spsr[5]=saved;self.set_cpsr_masked((saved&0x40)|0x9b,0xff);self.r[14]=next;self.r[15]=4}
    fn swi_exception(&mut self,next:u32){let saved=self.cpsr;self.spsr[3]=saved;self.set_cpsr_masked((saved&0x40)|0x93,0xff);self.r[14]=next;self.r[15]=8}
    fn set_nz(&mut self,v:u32){self.cpsr=(self.cpsr&0x3fff_ffff)|(v&0x8000_0000)|if v==0{1<<30}else{0}}
    fn set_c(&mut self, c: bool) { if c { self.cpsr |= 1<<29 } else { self.cpsr &= !(1<<29) } }
    fn set_add_flags(&mut self, a:u32, b:u32, r:u32) { self.set_nz(r); self.set_c((a as u64+b as u64)>u32::MAX as u64); let v=(!(a^b)&(a^r))>>31!=0; if v{self.cpsr|=1<<28}else{self.cpsr&=!(1<<28)} }
    fn set_sub_flags(&mut self, a:u32, b:u32, r:u32) { self.set_nz(r); self.set_c(a>=b); let v=((a^b)&(a^r))>>31!=0; if v{self.cpsr|=1<<28}else{self.cpsr&=!(1<<28)} }
    fn set_adc_flags(&mut self,a:u32,b:u32,c:u32,r:u32){self.set_nz(r);self.set_c(a as u64+b as u64+c as u64>u32::MAX as u64);let s=a as i32 as i64+b as i32 as i64+c as i64;let v=s>i32::MAX as i64||s<i32::MIN as i64;if v{self.cpsr|=1<<28}else{self.cpsr&=!(1<<28)}}
    fn set_sbc_flags(&mut self,a:u32,b:u32,borrow:u32,r:u32){self.set_nz(r);self.set_c(a as u64>=b as u64+borrow as u64);let s=a as i32 as i64-b as i32 as i64-borrow as i64;let v=s>i32::MAX as i64||s<i32::MIN as i64;if v{self.cpsr|=1<<28}else{self.cpsr&=!(1<<28)}}
    fn mul_cycles(v:u32)->u64{if v>>8==0||v>>8==0x00ff_ffff{1}else if v>>16==0||v>>16==0xffff{2}else if v>>24==0||v>>24==0xff{3}else{4}}
    fn mul_long_cycles(v:u32,signed:bool)->u64{if v>>8==0||signed&&v>>8==0x00ff_ffff{1}else if v>>16==0||signed&&v>>16==0xffff{2}else if v>>24==0||signed&&v>>24==0xff{3}else{4}}
    fn breaks_cart_prefetch(op:u32,thumb:bool)->bool{if thumb{let op=op as u16;if op&0xfc00==0x4000{return matches!((op>>6)&15,2|3|4|7|13)}if op&0xf800==0x4800{return true}if op&0xf000==0x5000||op&0xe000==0x6000||op&0xf000==0x8000||op&0xf000==0x9000{return true}if op&0xf600==0xb400||op&0xf000==0xc000{return op&0x0800!=0}false}else{if op&0x0f80_00f0==0x0080_0090||op&0x0fb0_0ff0==0x0100_0090||op&0x0fc0_00f0==0x0000_0090{return true}if op&0x0e00_0090==0x0000_0090{return true}match(op>>25)&7{4=>op>>20&1!=0,2|3=>true,0|1=>op&0x0200_0010==0x10,_=>false}}}
    fn prefetch_disable_bug(op:u32,thumb:bool)->bool{if thumb{let op=op as u16;if op&0xfc00==0x4000{return matches!((op>>6)&15,2|3|4|7|13)}if op&0xf800==0x4800{return true}if op&0xf000==0x5000{return(op>>9)&7>=3}if op&0xe000==0x6000||op&0xf000==0x8000||op&0xf000==0x9000||op&0xf600==0xb400||op&0xf000==0xc000{return op&0x0800!=0}false}else{if op&0x0f80_00f0==0x0080_0090||op&0x0fb0_0ff0==0x0100_0090||op&0x0fc0_00f0==0x0000_0090{return true}if op&0x0e00_0090==0x0000_0090{return op>>20&1!=0}match(op>>25)&7{4=>op>>20&1!=0,2|3=>op>>20&1!=0,0|1=>op&0x0200_0010==0x10,_=>false}}}
    fn operand2_c(&self,op:u32)->(u32,Option<bool>){if op>>25&1!=0{let n=((op>>8)&15)*2;let v=(op&255).rotate_right(n);return(v,if n==0{None}else{Some(v>>31!=0)})}let reg=op>>4&1!=0;let rm=(op&15)as usize;let a=self.r[rm].wrapping_add(if reg&&rm==15{4}else{0});let ty=(op>>5)&3;let raw=if reg{self.r[((op>>8)&15)as usize]&255}else{(op>>7)&31};if reg&&raw==0{return(a,None)}match ty{0=>if raw==0{(a,None)}else if raw<32{(a<<raw,Some(a>>(32-raw)&1!=0))}else if raw==32{(0,Some(a&1!=0))}else{(0,Some(false))},1=>{let n=if !reg&&raw==0{32}else{raw};if n<32{(a>>n,Some(a>>(n-1)&1!=0))}else if n==32{(0,Some(a>>31!=0))}else{(0,Some(false))}},2=>{let n=if !reg&&raw==0{32}else{raw};if n<32{(((a as i32)>>n)as u32,Some(a>>(n-1)&1!=0))}else{(((a as i32)>>31)as u32,Some(a>>31!=0))}},_=>{if !reg&&raw==0{let c=(self.cpsr>>29)&1;((a>>1)|(c<<31),Some(a&1!=0))}else{let n=raw&31;if n==0{(a,Some(a>>31!=0))}else{let v=a.rotate_right(n);(v,Some(v>>31!=0))}}}}
    }
    fn operand2(&self,op:u32)->u32{self.operand2_c(op).0}
    fn step_arm(&mut self,op:u32){let pc=self.r[15];let prev_exec=self.last_exec_pc;self.last_exec_pc=pc;self.r[15]=pc.wrapping_add(8);if !self.cond(op>>28){self.r[15]=pc+4;return}
        if op&0x0fff_fff0==0x012f_ff10 {let x=self.r[(op&15)as usize];self.cpsr=(self.cpsr&!0x20)|((x&1)<<5);self.r[15]=x&if x&1!=0{!1}else{!3};self.cycles+=if x&1!=0{self.thumb_refill_cycle(self.r[15])}else{self.arm_refill_cycle(self.r[15])};return}
        if op&0x0f00_0000==0x0f00_0000{self.cycles+=self.arm_refill_cycle(pc.wrapping_add(4));self.swi_exception(pc+4);return}
        if op&0x0fff_0ff0==0x016f_0f10||op&0x0f90_0ff0==0x0100_0050||op&0xfff0_00f0==0xe120_0070||matches!(op&0x0fff_fff0,0x012f_ff20|0x012f_ff30)||op&0x0f90_0090==0x0100_0080||op&0x0ff0_00f0==0x0040_0090||op&0x0f80_0f90==0x0180_0f90{self.undefined_exception(pc+4);return}
        if op&0x0fbf_0fff==0x010f_0000{let rd=((op>>12)&15)as usize;if rd==15{self.undefined_exception(pc+4);return}let bank=Self::mode_bank(self.cpsr);self.r[rd]=if op&0x0040_0000!=0{self.spsr[bank]}else{self.cpsr};self.r[15]=pc+4;return}
        if op&0x0fb0_fff0==0x0120_f000||op&0x0fb0_f000==0x0320_f000{if op>>25&1==0&&op&15==15{self.undefined_exception(pc+4);return}let v=if op>>25&1!=0{let x=op&255;x.rotate_right(((op>>8)&15)*2)}else{self.r[(op&15)as usize]};let fields=(op>>16)&15;let mut mask=0;if fields&1!=0{mask|=0xff}if fields&2!=0{mask|=0xff00}if fields&4!=0{mask|=0xff0000}if fields&8!=0{mask|=0xff000000}mask&=0xff00_00ff;if op&0x0040_0000!=0{let bank=Self::mode_bank(self.cpsr);if bank!=0{self.spsr[bank]=(self.spsr[bank]&!mask)|(v&mask)}}else{mask&=!0x20;if self.cpsr&31==0x10{mask&=0xff00_0000}self.set_cpsr_masked(v,mask)}self.r[15]=pc+4;return}
        if op&0x0f00_0f10==0x0e00_0e10{let load=op>>20&1!=0;self.cycles+=if load{2}else{1};if load{let rd=((op>>12)&15)as usize;if rd==15{self.cpsr=(self.cpsr&0x0fff_ffff)|(self.open_bus&0xf000_0000)}else{self.r[rd]=self.open_bus}}self.r[15]=pc+4;return}
        if op&0x0f80_00f0==0x0080_0090{let rdhi=((op>>16)&15)as usize;let rdlo=((op>>12)&15)as usize;let rs=((op>>8)&15)as usize;let rm=(op&15)as usize;if rdhi==15||rdlo==15||rs==15||rm==15{self.undefined_exception(pc+4);return}let signed=op>>22&1!=0;self.cycles+=Self::mul_long_cycles(self.r[rs],signed)+1+if op>>21&1!=0{1}else{0};let mut v=if signed{((self.r[rm]as i32 as i64)*(self.r[rs]as i32 as i64))as u64}else{self.r[rm]as u64*self.r[rs]as u64};if op>>21&1!=0{v=v.wrapping_add(((self.r[rdhi]as u64)<<32)|self.r[rdlo]as u64)}self.r[rdlo]=v as u32;self.r[rdhi]=(v>>32)as u32;if op>>20&1!=0{self.set_nz(self.r[rdhi]);if v==0{self.cpsr|=1<<30}else{self.cpsr&=!(1<<30)}}self.r[15]=pc+4;return}
        if op&0x0fb0_0ff0==0x0100_0090{let rn=((op>>16)&15)as usize;let rd=((op>>12)&15)as usize;let rm=(op&15)as usize;if rn==15||rd==15||rm==15{self.undefined_exception(pc+4);return}let a=self.r[rn];let word=op&0x0040_0000==0;self.cycles+=self.data_cycles(a,word)*2+1;if !word{let old=self.data_read8(a);self.data_write8(a,self.r[rm]as u8);self.r[rd]=old as u32}else{let old=self.data_read32(a);self.write32(a,self.r[rm]);self.r[rd]=old}self.r[15]=pc+4;return}
        if op&0x0fc0_00f0==0x0000_0090{let rd=((op>>16)&15)as usize;let rn=((op>>12)&15)as usize;let rs=((op>>8)&15)as usize;let rm=(op&15)as usize;if rd==15||rs==15||rm==15||op>>21&1!=0&&rn==15{self.undefined_exception(pc+4);return}self.cycles+=Self::mul_cycles(self.r[rs])+if op>>21&1!=0{1}else{0};let mut v=self.r[rm].wrapping_mul(self.r[rs]);if op>>21&1!=0{v=v.wrapping_add(self.r[rn])}self.r[rd]=v;if op>>20&1!=0{self.set_nz(v)}if self.r[15]==pc+8{self.r[15]=pc+4}return}
        if op&0x0e00_0090==0x0000_0090{let rn=((op>>16)&15)as usize;let rd=((op>>12)&15)as usize;let pre=op>>24&1!=0;if rn==15&&(!pre||op>>21&1!=0)||!pre&&op&0x0020_0000!=0{self.undefined_exception(pc+4);return}let up=op>>23&1!=0;let imm=op>>22&1!=0;if !imm&&(op&0x0f00!=0||op&15==15){self.undefined_exception(pc+4);return}let load=op>>20&1!=0;let ty=(op>>5)&3;if !load&&ty>=2||load&&ty==0{self.undefined_exception(pc+4);return}let off=if imm{((op>>8)&15)*16+(op&15)}else{self.r[(op&15)as usize]};let delta=if up{off}else{0u32.wrapping_sub(off)};let a=if pre{self.r[rn].wrapping_add(delta)}else{self.r[rn]};self.cycles+=self.data_cycles(a,false)+if load{1}else{0};if load{self.r[rd]=match ty{1=>self.load16(a),2=>self.data_read8(a)as i8 as i32 as u32,_=>self.load16s(a)}}else if ty==1{self.write16(a,if rd==15{(pc+12)as u16}else{self.r[rd]as u16})}let wb=(!pre||op>>21&1!=0)&&!(load&&rn==rd);if wb{self.r[rn]=self.r[rn].wrapping_add(delta)}if load&&rd==15{self.r[15]&=!3;self.cycles+=self.arm_refill_cycle(self.r[15])}else{self.r[15]=pc+4}return}
        if op&0x0e00_0010==0x0600_0010{self.undefined_exception(pc+4);return}
        if op&0x0e00_0090==0x0000_0010&&(op>>8)&15==15{self.undefined_exception(pc+4);return}
        if (op>>25)&7<=1&&matches!((op>>21)&15,8..=11)&&op&0x0010_0000==0{self.undefined_exception(pc+4);return}
        match (op>>25)&7 {
            5=>{let mut d=((op&0x00ff_ffff)<<2)as i32;if d&0x0200_0000!=0{d|=!0x03ff_ffff}if op>>24&1!=0{self.r[14]=pc+4}self.r[15]=(pc.wrapping_add(8) as i32).wrapping_add(d)as u32;self.cycles+=self.arm_refill_cycle(self.r[15]);}
            4=>{let rn=((op>>16)&15)as usize;if rn==15{self.undefined_exception(pc+4);return}let mut list=op&0xffff;let empty=list==0;if empty{list=0x8000}let up=op>>23&1!=0;let pre=op>>24&1!=0;let load=op>>20&1!=0;let user=op>>22&1!=0&&(!load||list&0x8000==0);let fiq=Self::mode_bank(self.cpsr)==1;let count=if empty{16}else{list.count_ones()};let base=self.r[rn];let newbase=if up{base.wrapping_add(4*count)}else{base.wrapping_sub(4*count)};let first=list.trailing_zeros();let mut addr=if up{base.wrapping_add(if pre{4}else{0})}else{base.wrapping_sub(4*count).wrapping_add(if pre{0}else{4})};let mut seq=false;for i in 0..16{if list>>i&1!=0{self.cycles+=self.data_cycles_seq(addr,true,seq);seq=true;if load{let v=self.data_read32(addr&!3);if user{match i{8..=12 if fiq=>self.usr_r8_12[i as usize-8]=v,13=>self.bank_sp[0]=v,14=>self.bank_lr[0]=v,_=>self.r[i as usize]=v}}else{self.r[i as usize]=v}}else{let v=if i as usize==rn&&op>>21&1!=0&&i!=first{newbase}else if i==15{pc+12}else if user{match i{8..=12 if fiq=>self.usr_r8_12[i as usize-8],13=>self.bank_sp[0],14=>self.bank_lr[0],_=>self.r[i as usize]}}else{self.r[i as usize]};self.write32(addr,v)}addr=addr.wrapping_add(4)}}if load{self.cycles+=1;if list&0x8000!=0{let thumb=op>>22&1!=0&&self.spsr[Self::mode_bank(self.cpsr)]&0x20!=0;let target=self.r[15]&if thumb{!1}else{!3};self.cycles+=if thumb{self.thumb_refill_cycle(target)}else{self.arm_refill_cycle(target)};if matches!(pc>>24,0x08..=0x0d){self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(4),false,false)*2;if empty{self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(4),false,false)+self.arm_refill_cycle(pc.wrapping_add(4))}}}else if matches!(pc>>24,0x08..=0x0d){self.cycles+=if self.read16(0x0400_0204)&0x4000!=0{2}else{self.cart_fetch_cycles(pc.wrapping_add(4),false,false)+1}}}else if matches!(pc>>24,0x08..=0x0d){if self.read16(0x0400_0204)&0x4000==0{self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(4),false,false)}self.cycles+=self.arm_refill_cycle(pc.wrapping_add(4))}if op>>21&1!=0&&!user&&!(load&&list>>rn&1!=0){self.r[rn]=newbase}}
            2|3=>{let rn=((op>>16)&15)as usize;let rd=((op>>12)&15)as usize;if op>>25&1!=0&&op&15==15{self.undefined_exception(pc+4);return}let mut off=if op>>25&1!=0{self.operand2(op&0xfff)}else{op&0xfff};if op>>23&1==0{off=(!off).wrapping_add(1)}let pre=op>>24&1!=0;let addr=if pre{self.r[rn].wrapping_add(off)}else{self.r[rn]};let load=op>>20&1!=0;let byte=op>>22&1!=0;self.cycles+=self.data_cycles(addr,!byte)+if load{1}else{0};if load{self.r[rd]=if byte{self.data_read8(addr)as u32}else{self.data_read32(addr)}}else if byte{self.data_write8(addr,if rd==15{(pc+12)as u8}else{self.r[rd]as u8})}else{self.write32(addr,if rd==15{pc+12}else{self.r[rd]})}let wb=(!pre||op>>21&1!=0)&&!(load&&rn==rd);if wb{self.r[rn]=self.r[rn].wrapping_add(off)}if load&&rd==15{self.r[15]&=!3;self.cycles+=self.arm_refill_cycle(self.r[15])}else if wb&&rn==15{self.cycles+=self.arm_refill_cycle(self.r[15])}}
            0|1=>{let reg_shift=op&0x0200_0010==0x10;if reg_shift{self.cycles+=1}let code=(op>>21)&15;let rn_i=((op>>16)&15)as usize;let rn=self.r[rn_i].wrapping_add(if reg_shift&&rn_i==15{4}else{0});let rd=((op>>12)&15)as usize;let(b,shc)=self.operand2_c(op);let ci=(self.cpsr>>29)&1;let res=match code{0=>rn&b,1=>rn^b,2=>rn.wrapping_sub(b),3=>b.wrapping_sub(rn),4=>rn.wrapping_add(b),5=>rn.wrapping_add(b).wrapping_add(ci),6=>rn.wrapping_sub(b).wrapping_sub(1-ci),7=>b.wrapping_sub(rn).wrapping_sub(1-ci),8=>rn&b,9=>rn^b,10=>rn.wrapping_sub(b),11=>rn.wrapping_add(b),12=>rn|b,13=>b,14=>rn&!b,_=>!b};let flags=op>>20&1!=0||matches!(code,8..=11);if !matches!(code,8..=11){self.r[rd]=res;if rd==15{let thumb=flags&&self.spsr[Self::mode_bank(self.cpsr)]&0x20!=0;let target=res&if thumb{!1}else{!3};self.cycles+=if thumb{self.thumb_refill_cycle(target)}else{self.arm_refill_cycle(target)}}}if flags{match code{2|10=>self.set_sub_flags(rn,b,res),3=>self.set_sub_flags(b,rn,res),4|11=>self.set_add_flags(rn,b,res),5=>self.set_adc_flags(rn,b,ci,res),6=>self.set_sbc_flags(rn,b,1-ci,res),7=>self.set_sbc_flags(b,rn,1-ci,res),_=>{self.set_nz(res);if let Some(c)=shc{self.set_c(c)}}}}}
            _=>self.undefined_exception(pc+4)
        } if (op>>25)&7==4&&prev_exec.wrapping_add(4)==pc&&matches!(pc>>24,0x08..=0x0d){let prev=self.read32(prev_exec);if (prev>>25)&7==4{if prev>>20&1!=0&&prev&0x8000==0&&(op>>20&1==0||op&0x8000==0)||prev>>20&1==0&&op>>20&1==0{self.cycles=self.cycles.saturating_sub(self.cart_fetch_cycles(pc.wrapping_add(4),false,false)+1)}else if op>>20&1!=0&&op&0x8000==0&&prev>>20&1==0{let tail=if self.read16(0x0400_0204)&0x4000!=0{1}else{self.arm_refill_cycle(pc.wrapping_add(4))};self.cycles=self.cycles.saturating_sub(self.cart_fetch_cycles(pc.wrapping_add(4),false,false)+tail)}}}if((op>>25)&7)<=1&&op>>20&1!=0&&(op>>12)&15==15||((op>>25)&7)==4&&op>>22&1!=0&&op>>20&1!=0&&(op&0xffff==0||op&0x8000!=0){let bank=Self::mode_bank(self.cpsr);let saved=self.spsr[bank];self.set_cpsr_masked(saved,u32::MAX)}if (op>>25)&7!=5&&self.r[15]==pc.wrapping_add(8){self.r[15]=pc.wrapping_add(4)}self.r[15]&=if self.cpsr&0x20!=0{!1}else{!3};
    }
    fn step_thumb(&mut self, op:u16) {
        let pc=self.r[15];let prev_exec=self.last_exec_pc;self.last_exec_pc=pc; self.r[15]=pc+4;let mut wrote_pc=false;
        if op&0xf800==0xe800||op&0xff00==0xbe00{self.undefined_exception(pc+2);return}
        if op&0xf000==0xb000&&!matches!(op&0xff00,0xb000|0xb400|0xb500|0xbc00|0xbd00){self.undefined_exception(pc+2);return}
        if op&0xe000==0 { // shifts and add/subtract
            let rd=(op&7)as usize; let rs=((op>>3)&7)as usize;
            if op&0x1800!=0x1800 { let kind=(op>>11)&3; let n=((op>>6)&31)as u32; let a=self.r[rs];
                let (r,c)=match kind {0=>if n==0{(a,None)}else{(a<<n,Some(a>>(32-n)&1!=0))},1=>{let n=if n==0{32}else{n};(if n==32{0}else{a>>n},Some(a>>(n-1)&1!=0))},_=>{let n=if n==0{32}else{n};(((a as i32)>>n.min(31))as u32,Some(a>>(n.min(32)-1)&1!=0))}};
                self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}
            } else { let a=self.r[rs];let b=if op&0x0400!=0{((op>>6)&7)as u32}else{self.r[((op>>6)&7)as usize]};let sub=op&0x0200!=0;let r=if sub{a.wrapping_sub(b)}else{a.wrapping_add(b)};self.r[rd]=r;if sub{self.set_sub_flags(a,b,r)}else{self.set_add_flags(a,b,r)} }
        } else if op&0xe000==0x2000 { let rd=((op>>8)&7)as usize;let b=(op&255)as u32;let a=self.r[rd];match(op>>11)&3{0=>{self.r[rd]=b;self.set_nz(b)},1=>{let r=a.wrapping_sub(b);self.set_sub_flags(a,b,r)},2=>{let r=a.wrapping_add(b);self.r[rd]=r;self.set_add_flags(a,b,r)},_=>{let r=a.wrapping_sub(b);self.r[rd]=r;self.set_sub_flags(a,b,r)}}
        } else if op&0xfc00==0x4000 { let rd=(op&7)as usize;let rs=((op>>3)&7)as usize;let a=self.r[rd];let b=self.r[rs];match(op>>6)&15{
            0=>{self.r[rd]=a&b;self.set_nz(self.r[rd])},1=>{self.r[rd]=a^b;self.set_nz(self.r[rd])},
            2=>{self.cycles+=1;let n=b&255;let(r,c)=if n==0{(a,None)}else if n<32{(a<<n,Some(a>>(32-n)&1!=0))}else if n==32{(0,Some(a&1!=0))}else{(0,Some(false))};self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}},
            3=>{self.cycles+=1;let n=b&255;let(r,c)=if n==0{(a,None)}else if n<32{(a>>n,Some(a>>(n-1)&1!=0))}else if n==32{(0,Some(a>>31!=0))}else{(0,Some(false))};self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}},
            4=>{self.cycles+=1;let n=b&255;let(r,c)=if n==0{(a,None)}else if n<32{(((a as i32)>>n)as u32,Some(a>>(n-1)&1!=0))}else{(((a as i32)>>31)as u32,Some(a>>31!=0))};self.r[rd]=r;self.set_nz(r);if let Some(c)=c{self.set_c(c)}},
            5=>{let c=(self.cpsr>>29)&1;let r=a.wrapping_add(b).wrapping_add(c);self.r[rd]=r;self.set_adc_flags(a,b,c,r)},
            6=>{let borrow=1-((self.cpsr>>29)&1);let bb=b.wrapping_add(borrow);let r=a.wrapping_sub(bb);self.r[rd]=r;self.set_sbc_flags(a,b,borrow,r)},
            7=>{self.cycles+=1;let n=b&31;let r=a.rotate_right(n);self.r[rd]=r;self.set_nz(r);if b&255!=0{self.set_c(r>>31!=0)}},
            8=>self.set_nz(a&b),9=>{let r=0u32.wrapping_sub(b);self.r[rd]=r;self.set_sub_flags(0,b,r)},10=>{let r=a.wrapping_sub(b);self.set_sub_flags(a,b,r)},11=>{let r=a.wrapping_add(b);self.set_add_flags(a,b,r)},
            12=>{self.r[rd]=a|b;self.set_nz(self.r[rd])},13=>{self.cycles+=Self::mul_cycles(a);self.r[rd]=a.wrapping_mul(b);self.set_nz(self.r[rd])},14=>{self.r[rd]=a&!b;self.set_nz(self.r[rd])},15=>{self.r[rd]=!b;self.set_nz(self.r[rd])},_=>{}}
        } else if op&0xfc00==0x4400 {let rs=((op>>3)&15)as usize;let rd=((op&7)|((op>>4)&8))as usize;let a=if rd==15{pc+4}else{self.r[rd]};let b=if rs==15{pc+4}else{self.r[rs]};match(op>>8)&3{0=>{self.r[rd]=a.wrapping_add(b);if rd==15{self.r[15]&=!1;self.cycles+=self.thumb_refill_cycle(self.r[15]);wrote_pc=true}},1=>{let r=a.wrapping_sub(b);self.set_sub_flags(a,b,r)},2=>{self.r[rd]=b;if rd==15{self.r[15]&=!1;self.cycles+=self.thumb_refill_cycle(self.r[15]);wrote_pc=true}},_=>if op&0x80!=0{self.undefined_exception(pc+2);wrote_pc=true}else{let x=b;self.cpsr=(self.cpsr&!0x20)|((x&1)<<5);self.r[15]=x&if x&1!=0{!1}else{!3};self.cycles+=if x&1!=0{self.thumb_refill_cycle(self.r[15])}else{self.arm_refill_cycle(self.r[15])};wrote_pc=true}}
        } else if op&0xf800==0x4800 {let rd=((op>>8)&7)as usize;let a=((pc+4)&!3)+((op&255)as u32)*4;self.cycles+=self.data_cycles(a,true)+1;self.r[rd]=self.data_read32(a)
        } else if op&0xf000==0x5000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let ro=((op>>6)&7)as usize;let a=self.r[rb].wrapping_add(self.r[ro]);let ty=(op>>9)&7;self.cycles+=self.data_cycles(a,matches!(ty,0|4))+if ty>=3{1}else{0};match ty{0=>self.write32(a,self.r[rd]),1=>self.write16(a,self.r[rd]as u16),2=>self.data_write8(a,self.r[rd]as u8),3=>self.r[rd]=self.data_read8(a)as i8 as i32 as u32,4=>self.r[rd]=self.data_read32(a),5=>self.r[rd]=self.load16(a),6=>self.r[rd]=self.data_read8(a)as u32,_=>self.r[rd]=self.load16s(a)}
        } else if op&0xe000==0x6000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let load=op&0x0800!=0;let byte=op&0x1000!=0;let n=((op>>6)&31)as u32;let a=self.r[rb]+if byte{n}else{n*4};self.cycles+=self.data_cycles(a,!byte)+if load{1}else{0};if load{self.r[rd]=if byte{self.data_read8(a)as u32}else{self.data_read32(a)}}else if byte{self.data_write8(a,self.r[rd]as u8)}else{self.write32(a,self.r[rd])}
        } else if op&0xf000==0x8000 {let rd=(op&7)as usize;let rb=((op>>3)&7)as usize;let a=self.r[rb]+(((op>>6)&31)as u32)*2;let load=op&0x0800!=0;self.cycles+=self.data_cycles(a,false)+if load{1}else{0};if load{self.r[rd]=self.load16(a)}else{self.write16(a,self.r[rd]as u16)}
        } else if op&0xf000==0x9000 {let rd=((op>>8)&7)as usize;let a=self.r[13]+((op&255)as u32)*4;let load=op&0x0800!=0;self.cycles+=self.data_cycles(a,true)+if load{1}else{0};if load{self.r[rd]=self.data_read32(a)}else{self.write32(a,self.r[rd])}
        } else if op&0xf000==0xa000 {let rd=((op>>8)&7)as usize;self.r[rd]=if op&0x0800!=0{self.r[13]}else{(pc+4)&!3}+((op&255)as u32)*4
        } else if op&0xf600==0xb400 {let pop=op&0x0800!=0;let extra=op&0x0100!=0;let list=op&255;if list==0&&!extra{if pop{let a=self.r[13]&!3;self.cycles+=self.data_cycles_seq(a,true,false)+1;self.r[15]=self.data_read32(a)&!1;self.cycles+=self.thumb_refill_cycle(self.r[15]);if matches!(pc>>24,0x08..=0x0d){let n=self.cart_fetch_cycles(pc.wrapping_add(2),true,false);self.cycles+=if self.read16(0x0400_0204)&0x4000!=0{n*2-1}else{n*2+1}}self.r[13]=self.r[13].wrapping_add(0x40);wrote_pc=true}else{self.r[13]=self.r[13].wrapping_sub(0x40);self.cycles+=self.data_cycles_seq(self.r[13],false,false);self.write32(self.r[13],pc+4)}}else if pop{let mut seq=false;for i in 0..8{if list>>i&1!=0{let a=self.r[13]&!3;self.cycles+=self.data_cycles_seq(a,true,seq);seq=true;self.r[i]=self.data_read32(a);self.r[13]+=4}}if extra{let a=self.r[13]&!3;self.cycles+=self.data_cycles_seq(a,true,seq);self.r[15]=self.data_read32(a)&!1;self.cycles+=self.thumb_refill_cycle(self.r[15]);self.r[13]+=4;wrote_pc=true}let cart=matches!(pc>>24,0x08..=0x0d);let prefetched=cart&&self.read16(0x0400_0204)&0x4000!=0;if extra&&cart{self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(2),true,false)*if prefetched{2}else{1}}else if !prefetched{self.cycles+=1;if cart{self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(2),true,false)}}}else{let new_sp=self.r[13].wrapping_sub((list.count_ones()+extra as u32)*4);let mut a=new_sp;let mut seq=false;for i in 0..8{if list>>i&1!=0{self.cycles+=self.data_cycles_seq(a,true,seq);seq=true;self.write32(a,self.r[i]);a+=4}}if extra{self.cycles+=self.data_cycles_seq(a,true,seq);self.write32(a,self.r[14])}self.r[13]=new_sp;if matches!(pc>>24,0x08..=0x0d){if self.read16(0x0400_0204)&0x4000==0{self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(2),true,false)}else{self.cycles=self.cycles.saturating_sub(1)}}}
        } else if op&0xff00==0xb000 {let d=((op&127)as u32)*4;if op&0x80!=0{self.r[13]-=d}else{self.r[13]+=d}
        } else if op&0xf000==0xc000 {let rb=((op>>8)&7)as usize;let list=op&255;let load=op&0x0800!=0;let mut a=self.r[rb];let newbase=a.wrapping_add(list.count_ones()*4);let first=list.trailing_zeros()as usize;if list==0{self.cycles+=self.data_cycles_seq(a,true,false);if load{self.r[15]=self.data_read32(a&!3)&!1;self.cycles+=1+self.thumb_refill_cycle(self.r[15]);if matches!(pc>>24,0x08..=0x0d){let n=self.cart_fetch_cycles(pc.wrapping_add(2),true,false);self.cycles+=if self.read16(0x0400_0204)&0x4000!=0{n*2-1}else{n*2+1}}wrote_pc=true}else{self.write32(a,pc+4);if matches!(pc>>24,0x08..=0x0d)&&self.read16(0x0400_0204)&0x4000==0{self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(2),true,false)}}self.r[rb]=a.wrapping_add(0x40)}else{let mut seq=false;for i in 0..8{if list>>i&1!=0{self.cycles+=self.data_cycles_seq(a,true,seq);seq=true;if load{self.r[i]=self.data_read32(a&!3)}else{self.write32(a,if i==rb&&i!=first{newbase}else{self.r[i]})}a+=4}}if load{self.cycles+=1}if matches!(pc>>24,0x08..=0x0d){if self.read16(0x0400_0204)&0x4000==0{self.cycles+=self.cart_fetch_cycles(pc.wrapping_add(2),true,false)}else{self.cycles=self.cycles.saturating_sub(1)}}if !load||list>>rb&1==0{self.r[rb]=a}}
        } else if op&0xf000==0xd000 {let c=((op>>8)&15)as u32;if c==15{self.cycles+=self.thumb_refill_cycle(pc.wrapping_add(2));self.swi_exception(pc+2);wrote_pc=true}else if c==14{self.undefined_exception(pc+2);wrote_pc=true}else if self.cond(c){self.r[15]=(pc+4).wrapping_add(((op as i8 as i32)*2)as u32);self.cycles+=self.thumb_refill_cycle(self.r[15]);wrote_pc=true}
        } else if op&0xf800==0xe000 {let d=(((op&0x7ff)as i16)<<5>>4)as i32;self.r[15]=(pc+4).wrapping_add(d as u32);self.cycles+=self.thumb_refill_cycle(self.r[15]);wrote_pc=true
        } else if op&0xf800==0xf000 {self.r[14]=(pc+4).wrapping_add(((((op&0x7ff)as i16)<<5>>5)as i32 as u32)<<12)
        } else if op&0xf800==0xf800 {let t=self.r[14].wrapping_add(((op&0x7ff)as u32)*2);self.r[14]=(pc+2)|1;self.r[15]=t;self.cycles+=self.thumb_refill_cycle(t);wrote_pc=true}
        if prev_exec.wrapping_add(2)==pc&&matches!(pc>>24,0x08..=0x0d){let prev=self.read16(prev_exec);let cur=op&0xf800;let old=prev&0xf800;if(cur==0xc000&&matches!(old,0xc000|0xc800))||(cur==0xc800&&old==0xc800){let overlap=if self.read16(0x0400_0204)&0x4000!=0{1}else{self.thumb_refill_cycle(pc)};self.cycles=self.cycles.saturating_sub(overlap)}else if cur==0xc800&&old==0xc000{let overlap=if self.read16(0x0400_0204)&0x4000!=0{1}else{self.cart_fetch_cycles(pc.wrapping_add(2),true,false)+2};self.cycles=self.cycles.saturating_sub(overlap)}}
        if !wrote_pc&&self.r[15]==pc+4{self.r[15]=pc+2}
    }
    fn step(&mut self){self.update_sio();self.update_timers();let pc=self.r[15];let thumb=self.cpsr&0x20!=0;let break_prefetch;let prefetch_bug;let early;let seq=self.last_fetch_thumb==thumb&&pc==self.last_fetch_pc.wrapping_add(if thumb{2}else{4});self.last_fetch_pc=pc;self.last_fetch_thumb=thumb;self.open_bus=if thumb{let region=pc>>24;if region==3{let h=self.read16(pc.wrapping_add(4))as u32;if pc&2==0{h|(self.open_bus&0xffff_0000)}else{(self.open_bus&0xffff)|(h<<16)}}else if region==0||region==7{let(lo,hi)=if pc&2==0{(self.read16(pc.wrapping_add(4)),self.read16(pc.wrapping_add(6)))}else{(self.read16(pc.wrapping_add(2)),self.read16(pc.wrapping_add(4)))};(lo as u32)|((hi as u32)<<16)}else{let h=self.read16(pc.wrapping_add(4))as u32;h|(h<<16)}}else{self.read32(pc.wrapping_add(8))};if thumb{let op=self.read16(pc);let paired_block_store=seq&&op&0xf800==0xc000&&self.read16(pc.wrapping_sub(2))&0xf800==0xc800&&matches!(pc>>24,0x08..=0x0d)&&self.read16(0x0400_0204)&0x4000==0;break_prefetch=Self::breaks_cart_prefetch(op as u32,true);prefetch_bug=Self::prefetch_disable_bug(op as u32,true);early=if matches!(pc>>24,0x08..=0x0d)&&!seq&&prefetch_bug&&self.read16(0x0400_0204)&0x4000==0{self.cart_fetch_cycles(pc,thumb,false).saturating_sub(self.cart_fetch_cycles(pc,thumb,true))}else{0};if pc<0x4000{self.bios_latch=self.open_bus}self.step_thumb(op);if paired_block_store{self.cycles=self.cycles.saturating_sub(self.thumb_refill_cycle(pc))}}else{let op=self.read32(pc);break_prefetch=Self::breaks_cart_prefetch(op,false);prefetch_bug=Self::prefetch_disable_bug(op,false);early=if matches!(pc>>24,0x08..=0x0d)&&!seq&&prefetch_bug&&self.read16(0x0400_0204)&0x4000==0{self.cart_fetch_cycles(pc,thumb,false).saturating_sub(self.cart_fetch_cycles(pc,thumb,true))}else{0};self.cycles+=early;if pc<0x4000{self.bios_latch=self.open_bus}self.step_arm(op);if matches!(pc>>24,0x08..=0x0d)&&self.read16(0x0400_0204)&0x4000!=0&&(op>>25)&7==4&&op>>20&1!=0&&op&0x8000!=0{self.cycles+=if seq{4}else{11}}}if break_prefetch&&matches!(pc>>24,0x08..=0x0d)&&self.read16(0x0400_0204)&0x4000==0&&self.r[15]==pc.wrapping_add(if thumb{2}else{4}){self.last_fetch_pc=u32::MAX}self.cycles+=(match pc>>24{0x08..=0x0d=>self.cart_fetch_cycles(pc,thumb,seq&&!(prefetch_bug&&self.read16(0x0400_0204)&0x4000==0)),0x0e|0x0f=>[4,3,2,8][(self.read16(0x0400_0204)&3)as usize],0x02=>if self.memctl&1!=0||self.memctl&0x20==0{1}else{let w=16-((self.memctl>>24)&15)as u64;if thumb{w}else{w*2}},0x05|0x06=>(if thumb{1}else{2})+self.video_bus_busy()as u64,0x07=>1+self.video_bus_busy()as u64,_=>1})-early}
    fn hardware_irq(&mut self){
        self.update_sio();self.update_key_irq();self.update_rtc_irq();
        let pending=self.read16(0x0400_0200)&self.read16(0x0400_0202);
        let wake=if self.halt_intr{if self.halt_stop{pending&self.halt_mask}else{pending}}else{pending};
        let waiting=wake!=0&&self.halt_intr&&!self.halt_stop;let wait_mask=self.halt_mask;
        if wake!=0{self.halted=false;self.halt_intr=false;self.halt_stop=false}
        if pending==0||self.read16(0x0400_0208)&1==0||self.cpsr&0x80!=0{if waiting{self.halted=true;self.halt_intr=true;self.halt_mask=wait_mask}return}
        let saved_r=self.r;let saved_c=self.cpsr;let saved_sp=self.bank_sp;let saved_lr=self.bank_lr;let saved_spsr=self.spsr;let saved_usr=self.usr_r8_12;let saved_fiq=self.fiq_r8_12;let pc=self.r[15];
        self.spsr[2]=self.cpsr;self.set_cpsr_masked((self.cpsr&0x40)|0x92,0xff);self.r[14]=pc+4;self.r[15]=0x18;
        let mut ok=false;for n in 0..100_000{self.irq_steps=n;self.step();if self.cpsr&31==saved_c&31&&self.r[15]==pc{ok=true;break}}
        self.irq_pc=self.r[15];if !ok{self.r=saved_r;self.cpsr=saved_c;self.bank_sp=saved_sp;self.bank_lr=saved_lr;self.spsr=saved_spsr;self.usr_r8_12=saved_usr;self.fiq_r8_12=saved_fiq}
        if waiting{let flags=self.read16(0x0300_7ff8);if flags&wait_mask!=0{self.write16(0x0300_7ff8,flags&!wait_mask)}else{self.halted=true;self.halt_intr=true;self.halt_mask=wait_mask}}
    }
    fn vblank_callback(&mut self){self.hardware_irq();for y in 160..228{self.scanline_override=y;if y!=160&&!self.vcount_write_seen(y)&&self.io[4]&32!=0&&self.io[5]==y{self.io[0x202]|=4;self.hardware_irq()}if self.io[4]&16!=0{self.in_hblank=true;self.io[0x202]|=2;self.hardware_irq();self.in_hblank=false}}self.scanline_override=160}
    fn active_bg_count(&self)->u32{let dc=self.io16_raw(0);let mask=match dc&7{0=>15,1=>7,2=>12,3..=5=>4,_=>0};((dc>>8)&mask).count_ones()}
    fn text_bg_pixel(&self,bg:usize,x:usize,y:usize)->Option<(u16,u16)>{let cnt=self.read16(0x0400_0008+(bg as u32)*2);let mos=self.io16_raw(0x4c);let(mx,my)=if cnt&0x40!=0{(((mos&15)+1)as usize,(((mos>>4)&15)+1)as usize)}else{(1,1)};let sx=(x-x%mx+self.io16_raw(0x10+bg*4)as usize)&511;let sy=(y-y%my+self.io16_raw(0x12+bg*4)as usize)&511;let size=(cnt>>14)&3;let(w,h)=match size{0=>(256,256),1=>(512,256),2=>(256,512),_=>(512,512)};let px=sx%w;let py=sy%h;let block=(px/256)+(py/256)*(w/256);let map=(0x0600_0000+(((cnt>>8)&31)as u32)*0x800+(block as u32)*0x800)+((((py&255)/8)*32+(px&255)/8)as u32)*2;let e=self.read16(map);let mut tx=px&7;let mut ty=py&7;if e&0x400!=0{tx=7-tx}if e&0x800!=0{ty=7-ty}let tile=(e&0x3ff)as u32;let chr=0x0600_0000+(((cnt>>2)&3)as u32)*0x4000;if cnt&0x80!=0{let a=chr+tile*64+(ty*8+tx)as u32;let ix=if a>=0x0601_0000{if self.active_bg_count()!=1{return None}if tx&1==0{e as u8}else{(e>>8)as u8}}else{self.read8(a)}as u16;if ix==0{None}else{Some((self.read16(0x0500_0000+(ix as u32)*2),cnt&3))}}else{let a=chr+tile*32+(ty*4+tx/2)as u32;let b=if a>=0x0601_0000{if self.active_bg_count()!=1{return None}if tx/2&1==0{e as u8}else{(e>>8)as u8}}else{self.read8(a)};let ix=if tx&1==0{b&15}else{b>>4};if ix==0{None}else{let pal=(e>>12)as u32;Some((self.read16(0x0500_0000+(pal*16+ix as u32)*2),cnt&3))}}}
    fn affine_bg_pixel(&self,bg:usize,x:usize,y:usize)->Option<(u16,u16)>{let cnt=self.read16(0x0400_0008+(bg as u32)*2);let mos=self.io16_raw(0x4c);let(mx,my)=if cnt&0x40!=0{(((mos&15)+1)as usize,(((mos>>4)&15)+1)as usize)}else{(1,1)};let x=x-x%mx;let y=y-y%my;let o=0x20+(bg-2)*0x10;let pa=self.io16_raw(o)as i16 as i32;let pb=self.io16_raw(o+2)as i16 as i32;let pc=self.io16_raw(o+4)as i16 as i32;let pd=self.io16_raw(o+6)as i16 as i32;let sign28=|v:u32|->i32{((v<<4)as i32)>>4};let rx=sign28(self.io32_raw(o+8));let ry=sign28(self.io32_raw(o+12));let mut sx=(rx+pa*x as i32+pb*y as i32)>>8;let mut sy=(ry+pc*x as i32+pd*y as i32)>>8;let size=128i32<<((cnt>>14)&3);if cnt&0x2000!=0{sx=sx.rem_euclid(size);sy=sy.rem_euclid(size)}else if sx<0||sy<0||sx>=size||sy>=size{return None}let map=0x0600_0000+(((cnt>>8)&31)as u32)*0x800+(sy as u32/8)*(size as u32/8)+sx as u32/8;let tile=if map<0x0601_0000{self.read8(map)as u32}else{0};let chr=0x0600_0000+(((cnt>>2)&3)as u32)*0x4000;let ix=self.read8(chr+tile*64+((sy as u32&7)*8)+(sx as u32&7))as u32;if ix==0{None}else{Some((self.read16(0x0500_0000+ix*2),cnt&3))}}
    fn bitmap_bg_pixel(&self,mode:u16,x:usize,y:usize,dc:u16)->Option<(u16,u16)>{let cnt=self.read16(0x0400_000c);let mos=self.io16_raw(0x4c);let(mx,my)=if cnt&0x40!=0{(((mos&15)+1)as usize,(((mos>>4)&15)+1)as usize)}else{(1,1)};let x=x-x%mx;let y=y-y%my;let pa=self.io16_raw(0x20)as i16 as i32;let pb=self.io16_raw(0x22)as i16 as i32;let pc=self.io16_raw(0x24)as i16 as i32;let pd=self.io16_raw(0x26)as i16 as i32;let sign28=|v:u32|->i32{((v<<4)as i32)>>4};let sx=(sign28(self.io32_raw(0x28))+pa*x as i32+pb*y as i32)>>8;let sy=(sign28(self.io32_raw(0x2c))+pc*x as i32+pd*y as i32)>>8;let(w,h)=if mode==5{(160,128)}else{(240,160)};if sx<0||sy<0||sx>=w||sy>=h{return None}let page=if mode!=3&&dc&0x10!=0{0xa000}else{0};let c=if mode==4{let ix=self.read8(0x0600_0000+page+(sy*w+sx)as u32)as u32;self.read16(0x0500_0000+ix*2)}else{self.read16(0x0600_0000+page+((sy*w+sx)*2)as u32)};Some((c,cnt&3))}
    fn obj_limit(&self,y:usize,dc:u16)->usize{let dims=[[(8,8),(16,16),(32,32),(64,64)],[(16,8),(32,8),(32,16),(64,32)],[(8,16),(8,32),(16,32),(32,64)]];let budget=if dc&0x20!=0{954}else{1210};let mut used=0;for n in 0..128{let o=n*8;let a0=u16::from_le_bytes([self.oam[o],self.oam[o+1]]);if a0&0x0300==0x0200||a0&0x0c00==0x0c00{continue}let shape=((a0>>14)&3)as usize;if shape==3{continue}let a1=u16::from_le_bytes([self.oam[o+2],self.oam[o+3]]);let(w,h)=dims[shape][((a1>>14)&3)as usize];let affine=a0&0x0100!=0;let bh=if affine&&a0&0x0200!=0{h*2}else{h};let oy=(a0&0xff)as i32;let sy=if oy+bh>256{oy-256}else{oy};let dy=y as i32-sy;if dy<0||dy>=bh{continue}let bw=if affine&&a0&0x0200!=0{w*2}else{w};let cost=if affine{10+bw*2}else{w};if used+cost>budget{return n}used+=cost}128}
    fn obj_pixel_limited(&self,x:usize,y:usize,dc:u16,window:bool,limit:usize)->Option<(u16,u16,bool)>{let dims=[[(8,8),(16,16),(32,32),(64,64)],[(16,8),(32,8),(32,16),(64,32)],[(8,16),(8,32),(16,32),(32,64)]];for n in 0..limit{let o=n*8;let a0=u16::from_le_bytes([self.oam[o],self.oam[o+1]]);let a1=u16::from_le_bytes([self.oam[o+2],self.oam[o+3]]);let a2=u16::from_le_bytes([self.oam[o+4],self.oam[o+5]]);if a0&0x0300==0x0200||if window{a0&0x0c00!=0x0800}else{a0&0x0c00>=0x0800}{continue}let shape=((a0>>14)&3)as usize;if shape==3{continue}let size=((a1>>14)&3)as usize;let(w,h)=dims[shape][size];let affine=a0&0x0100!=0;let(bw,bh)=if affine&&a0&0x0200!=0{(w*2,h*2)}else{(w,h)};let ox=(a1&0x1ff)as i32;let oy=(a0&0xff)as i32;let sy=if oy+bh>256{oy-256}else{oy};let mut dx=x as i32-ox;if dx< -256{dx+=512}let mut dy=y as i32-sy;if dx<0||dy<0||dx>=bw||dy>=bh{continue}if a0&0x1000!=0{let m=self.read16(0x0400_004c);let mx=(((m>>8)&15)+1)as i32;let my=(((m>>12)&15)+1)as i32;dx-=x as i32%mx;dy-=y as i32%my}let(mut px,mut py)=if affine{let ai=((a1>>9)&31)as usize;let param=|k:usize|->i32{let q=ai*32+6+k*8;u16::from_le_bytes([self.oam[q],self.oam[q+1]])as i16 as i32};let cx=dx-bw/2;let cy=dy-bh/2;((param(0)*cx+param(1)*cy+(w/2)*256)>>8,(param(2)*cx+param(3)*cy+(h/2)*256)>>8)}else{(dx,dy)};if px<0||py<0||px>=w||py>=h{continue}if !affine{if a1&0x1000!=0{px=w-1-px}if a1&0x2000!=0{py=h-1-py}}let color256=a0&0x2000!=0;let raw=(a2&0x3ff)as u32;if dc&7>=3&&raw<512{continue}let base=raw&if color256{!1}else{!0};let stride=if dc&0x40!=0{(w/8)as u32*if color256{2}else{1}}else{32};let tile=base+(py as u32/8)*stride+(px as u32/8)*if color256{2}else{1};let addr=0x0601_0000+tile*32+(py as u32&7)*if color256{8}else{4}+(px as u32&7)/if color256{1}else{2};let b=self.read8(addr);let ix=if color256{b}else if px&1==0{b&15}else{b>>4};if ix==0{continue}let pi=if color256{ix as u32}else{((a2>>12)as u32)*16+ix as u32};let c=self.read16(0x0500_0200+pi*2);return Some((c,(a2>>10)&3,a0&0x0c00==0x0400))}None}
    #[cfg(test)] fn obj_pixel(&self,x:usize,y:usize,dc:u16,window:bool)->Option<(u16,u16,bool)>{self.obj_pixel_limited(x,y,dc,window,self.obj_limit(y,dc))}
    fn window_mask_limited(&self,x:usize,y:usize,dc:u16,obj_limit:usize)->u8{if dc&0xe000==0{return 0x3f}let inside=|v:usize,a:u8,b:u8,limit:u8|->bool{let v=v as u8;let end=if b>limit||a>b{limit}else{b};v>=a&&v<end};for w in 0..2{if dc&(0x2000<<w)==0{continue}let h=self.io16_raw(0x40+w*2);let v=self.io16_raw(0x44+w*2);if inside(x,(h>>8)as u8,h as u8,240)&&inside(y,(v>>8)as u8,v as u8,160){let wi=self.read16(0x0400_0048);return(if w==0{wi}else{wi>>8})as u8&0x3f}}if dc&0x9000==0x9000&&self.obj_pixel_limited(x,y,dc,true,obj_limit).is_some(){return self.read8(0x0400_004b)&0x3f}self.read8(0x0400_004a)&0x3f}
    #[cfg(test)] fn window_mask(&self,x:usize,y:usize,dc:u16)->u8{self.window_mask_limited(x,y,dc,self.obj_limit(y,dc))}
    fn rgba(c:u16)->u32{fn cv(v:u16)->u32{((v as u32)<<3)|((v as u32)>>2)}let r=cv(c&31);let g=cv((c>>5)&31);let b=cv((c>>10)&31);0xff00_0000|(b<<16)|(g<<8)|r}
    fn alpha(c:u16,d:u16,a:u16,b:u16)->u16{let f=|s:u16,t:u16|->u16{(((s as u32*a as u32+t as u32*b as u32)>>4).min(31))as u16};f(c&31,d&31)|(f((c>>5)&31,(d>>5)&31)<<5)|(f((c>>10)&31,(d>>10)&31)<<10)}
    fn brightness(c:u16,y:u16,up:bool)->u16{let f=|v:u16|->u16{if up{v+(((31-v)as u32*y as u32)>>4)as u16}else{v-(((v as u32*y as u32)>>4)as u16)}};f(c&31)|(f((c>>5)&31)<<5)|(f((c>>10)&31)<<10)}
    fn clock_psg(&mut self){self.psg_clock+=1;if self.psg_clock%128==0{for q in 0..4{let enabled=match q{0=>self.read16(0x0400_0064)&0x4000!=0,1=>self.read16(0x0400_006c)&0x4000!=0,2=>self.read16(0x0400_0074)&0x4000!=0,_=>self.read16(0x0400_007c)&0x4000!=0};if enabled&&self.psg_length[q]>0{self.psg_length[q]-=1;if self.psg_length[q]==0{match q{0|1=>self.psg_active[q]=false,2=>self.wave_active=false,_=>self.noise_active=false}}}}}if self.psg_clock%256==0&&self.psg_active[0]{let sw=self.io[0x60];let period=(sw>>4)&7;let shift=sw&7;if period!=0&&shift!=0{self.psg_sweep_count+=1;if self.psg_sweep_count>=period{self.psg_sweep_count=0;let delta=self.psg_sweep_freq>>shift;if sw&8!=0{self.psg_sweep_neg=true}let next=if sw&8!=0{self.psg_sweep_freq.wrapping_sub(delta)}else{self.psg_sweep_freq.wrapping_add(delta)};if next>0x7ff{self.psg_active[0]=false}else{self.psg_sweep_freq=next;let h=self.read16(0x0400_0064);self.io[0x64]=(next&255)as u8;self.io[0x65]=((h&0x7800|next)>>8)as u8;if sw&8==0&&next.wrapping_add(next>>shift)>0x7ff{self.psg_active[0]=false}}}}}if self.psg_clock%512==0{for q in [0usize,1,3]{let reg=if q<2{self.io[0x63+q*6]}else{self.io[0x79]};let period=reg&7;if period!=0{self.psg_env_count[q]+=1;if self.psg_env_count[q]>=period{self.psg_env_count[q]=0;if reg&8!=0{self.psg_env_vol[q]=self.psg_env_vol[q].saturating_add(1).min(15)}else{self.psg_env_vol[q]=self.psg_env_vol[q].saturating_sub(1)}}}}}}
    fn phase_slice(full:u64,sub:u64,part:u64)->u64{full*(part+1)/sub-full*part/sub}
    fn psg_sample_at(&mut self,sub:u64,part:u64)->(i32,i32){if self.io[0x84]&0x80==0{return(0,0)}let route=self.read16(0x0400_0080);let mut l=0;let mut r=0;for q in 0..2{if !self.psg_active[q]{continue}let h=self.read16(0x0400_0062+q as u32*6);let x=self.io16_raw(0x64+q*8);let f=(x&0x7ff)as u64;let inc=Self::phase_slice((4u64<<32)/(2048-f).max(1),sub,part);self.psg_phase[q]=(self.psg_phase[q]+inc)&0xffff_ffff;let duty=[1u64,2,4,6][((h>>6)&3)as usize];let hi=self.psg_phase[q]<(duty<<29);let vol=self.psg_env_vol[q]as i32;let s=if hi{vol*512}else{0};if route>>(8+q)&1!=0{r+=s}if route>>(12+q)&1!=0{l+=s}}(l,r)}
    #[cfg(test)] fn psg_sample(&mut self)->(i32,i32){self.psg_sample_at(1,0)}
    fn wave_sample_at(&mut self,sub:u64,part:u64)->(i32,i32){if !self.wave_active||self.io[0x84]&0x80==0||self.io[0x70]&0x80==0{return(0,0)}let h=self.read16(0x0400_0072);let x=self.io16_raw(0x74);let inc=Self::phase_slice((64u64<<32)/(2048-(x&0x7ff)as u64).max(1),sub,part);let count=if self.io[0x70]&0x20!=0{64}else{32};self.wave_phase=(self.wave_phase+inc)%((count as u64)<<32);let pos=(self.wave_phase>>32)as usize;let selected=((self.io[0x70]>>6)&1)as usize;let bank=selected^(if count==64{pos/32}else{0});let b=self.wave_ram[bank*16+(pos&31)/2];let raw=if pos&1==0{b>>4}else{b&15};let code=(h>>13)&3;let s=if h&0x8000!=0{raw as i32*384}else{match code{0=>0,1=>raw as i32*512,2=>raw as i32*256,_=>raw as i32*128}};let route=self.read16(0x0400_0080);(if route&0x4000!=0{s}else{0},if route&0x400!=0{s}else{0})}
    #[cfg(test)] fn wave_sample(&mut self)->(i32,i32){self.wave_sample_at(1,0)}
    fn noise_sample_at(&mut self,sub:u64,part:u64)->(i32,i32){if !self.noise_active||self.io[0x84]&0x80==0{return(0,0)}let h=self.read16(0x0400_007c);let code=(h&7)as u64;let div=if code==0{1}else{code*2};let shift=(h>>4)&15;let rate=524_288u64/(div<<shift).max(1);self.noise_phase+=Self::phase_slice(rate<<32,sub,part);let step=32768u64<<32;while self.noise_phase>=step{self.noise_phase-=step;let carry=self.noise_lfsr&1!=0;self.noise_lfsr>>=1;if carry{self.noise_lfsr^=if h&8!=0{0x60}else{0x6000}}self.noise_output=carry}let vol=self.psg_env_vol[3]as i32;let s=if self.noise_output{0}else{vol*512};let route=self.read16(0x0400_0080);(if route&0x8000!=0{s}else{0},if route&0x800!=0{s}else{0})}
    #[cfg(test)] fn noise_sample(&mut self)->(i32,i32){self.noise_sample_at(1,0)}
    fn dac_clip(&self,sample:i32)->i32{let bias=(self.io16_raw(0x88)&0x03fe)as i32;let level=sample.saturating_add(bias*32).clamp(0,1023*32);let quantum=64<<((self.io[0x89]>>6)&3);level/quantum*quantum-512*32}
    #[cfg(test)] fn mix_psg_from(&mut self,start:usize){for i in start..self.audio_pairs{if self.io[0x84]&0x80!=0{self.clock_psg()}let sub=1u64<<((self.io[0x89]>>6)&3);let route=self.read16(0x0400_0080);let ratio=[1,2,4,4][(self.io[0x82]&3)as usize];let direct=[self.audio[i*2]as i32,self.audio[i*2+1]as i32];let mut sum=[0i64;2];for part in 0..sub{let(mut l,mut r)=self.psg_sample_at(sub,part);let(wl,wr)=self.wave_sample_at(sub,part);let(nl,nr)=self.noise_sample_at(sub,part);l+=wl+nl;r+=wr+nr;l=l*ratio*(((route>>4)&7)as i32+1)/32;r=r*ratio*((route&7)as i32+1)/32;sum[0]+=self.dac_clip(direct[0]+l)as i64;sum[1]+=self.dac_clip(direct[1]+r)as i64}let raw=[(sum[0]/sub as i64)as i32,(sum[1]/sub as i64)as i32];self.filter_sample(i,raw)}}
    #[cfg(test)] fn mix_psg(&mut self){self.mix_psg_from(0)}
    #[cfg(test)] fn finish_audio_from(&mut self,start:usize){if self.halt_stop{return}if self.io[0x84]&0x80==0{self.audio[start*2..self.audio_pairs*2].fill(0)}self.mix_psg_from(start)}
    #[cfg(test)] fn finish_audio(&mut self){self.finish_audio_from(0)}
    fn direct_subsample(&mut self,sc:u16,sub:u64)->[i32;2]{for q in 0..2{let tn=if q==0{(sc>>10)&1}else{(sc>>14)&1}as usize;if let Some(timer_period)=self.timer_period_cycles(tn){let period=timer_period.saturating_mul(32768);self.fifo_phase[q]+=16_777_216/sub;while self.fifo_phase[q]>=period.max(1){self.fifo_phase[q]-=period.max(1);self.pop_sound_fifo(q)}}}let a=self.fifo_hold[0]as i32*if sc&4!=0{128}else{64};let b=self.fifo_hold[1]as i32*if sc&8!=0{128}else{64};[(if sc&0x200!=0{a}else{0})+(if sc&0x2000!=0{b}else{0}),(if sc&0x100!=0{a}else{0})+(if sc&0x1000!=0{b}else{0})]}
    #[cfg(test)] fn direct_sample(&mut self,sc:u16,sub:u64)->[i16;2]{let mut sum=[0i32;2];for _ in 0..sub{let v=self.direct_subsample(sc,sub);sum[0]+=v[0];sum[1]+=v[1]}[(sum[0]/sub as i32).clamp(-32768,32767)as i16,(sum[1]/sub as i32).clamp(-32768,32767)as i16]}
    fn mixed_sample(&mut self,sc:u16,sub:u64)->[i32;2]{if self.irq_cb!=0{self.irq_cb-=1;return[self.dac_clip(0);2]}self.clock_psg();let route=self.read16(0x0400_0080);let ratio=[1,2,4,4][(self.io[0x82]&3)as usize];let mut sum=[0i64;2];for part in 0..sub{let direct=self.direct_subsample(sc,sub);let(mut l,mut r)=self.psg_sample_at(sub,part);let(wl,wr)=self.wave_sample_at(sub,part);let(nl,nr)=self.noise_sample_at(sub,part);l=(l+wl+nl)*ratio*(((route>>4)&7)as i32+1)/32;r=(r+wr+nr)*ratio*((route&7)as i32+1)/32;sum[0]+=self.dac_clip(direct[0]+l)as i64;sum[1]+=self.dac_clip(direct[1]+r)as i64}[(sum[0]/sub as i64)as i32,(sum[1]/sub as i64)as i32]}
    fn filter_sample(&mut self,i:usize,raw:[i32;2]){for ch in 0..2{let delayed=self.audio_delay[ch][self.audio_delay_pos];self.audio_delay[ch][self.audio_delay_pos]=raw[ch];let y=(self.audio_hp_y[ch]+(delayed-self.audio_hp_x[ch])*256)*255/256;self.audio_hp_x[ch]=delayed;self.audio_hp_y[ch]=y;self.audio[i*2+ch]=(y/256).clamp(-32768,32767)as i16}self.audio_delay_pos=(self.audio_delay_pos+1)%3}
    fn reserve_audio_pairs(&mut self,end:usize){let need=end.saturating_mul(2);if need>self.audio.len(){self.audio.resize(need.next_power_of_two(),0)}}
    fn render(&mut self){
        let dc=self.read16(0x0400_0000);let mode=dc&7;
        if dc&0x80!=0{if self.blank_suffix<160{let saved=self.io[0];self.io[0]=self.preblank_dispcnt;self.render();self.io[0]=saved;self.fb[self.blank_suffix as usize*W..].fill(0xffff_ffff)}else{self.fb.fill(0xffff_ffff)}return}
        let bc=self.read16(0x0400_0050);let ba=self.read16(0x0400_0052);
        let eva=(ba&31).min(16);let evb=((ba>>8)&31).min(16);let evy=self.io16_raw(0x54).min(16);
        for y in 0..H{let obj_limit=if dc&0x1000!=0{self.obj_limit(y,dc)}else{0};for x in 0..W{
            let wm=self.window_mask_limited(x,y,dc,obj_limit);let mut layers:[Option<(u16,u16,u16,u16,bool)>;6]=[None;6];let mut used=0usize;
            for bg in 0..4{if dc>>(8+bg)&1==0||wm>>bg&1==0{continue}let px=match mode{0=>self.text_bg_pixel(bg,x,y),1 if bg<2=>self.text_bg_pixel(bg,x,y),1 if bg==2=>self.affine_bg_pixel(bg,x,y),2 if bg>=2=>self.affine_bg_pixel(bg,x,y),3..=5 if bg==2=>self.bitmap_bg_pixel(mode,x,y,dc),_=>None};if let Some((c,p))=px{layers[used]=Some((c,p,bg as u16+1,1u16<<bg,false));used+=1}}
            if dc&0x1000!=0&&wm&16!=0{if let Some((c,p,semi))=self.obj_pixel_limited(x,y,dc,false,obj_limit){layers[used]=Some((c,p,0,16,semi));used+=1}}
            layers[used]=Some((self.read16(0x0500_0000),4,6,32,false));used+=1;
            for i in 1..used{let q=layers[i].unwrap();let mut j=i;while j>0{let p=layers[j-1].unwrap();if(p.1,p.2)<=(q.1,q.2){break}layers[j]=layers[j-1];j-=1}layers[j]=Some(q)}
            let top=layers[0].unwrap();let second=layers[1].unwrap_or(top);let mut c=top.0;
            if wm&32!=0{let target2=used>1&&bc&(second.3<<8)!=0;if top.4&&target2{c=Self::alpha(c,second.0,eva,evb)}else if bc&top.3!=0{match bc>>6&3{1 if target2=>c=Self::alpha(c,second.0,eva,evb),2=>c=Self::brightness(c,evy,true),3=>c=Self::brightness(c,evy,false),_=>{}}}}
            self.fb[y*W+x]=Self::rgba(c)
        }}
        self.fb[..self.blank_prefix as usize*W].fill(0xffff_ffff);
        if self.io[2]&1!=0{for y in 0..H{for x in(0..W).step_by(2){let a=self.fb[y*W+x];let b=self.fb[y*W+x+1];self.fb[y*W+x]=(a&!0x0000_ff00)|(b&0x0000_ff00);self.fb[y*W+x+1]=(b&!0x0000_ff00)|(a&0x0000_ff00)}}}
    }
    fn run_frame(&mut self){self.blank_prefix=0;self.blank_suffix=0xff;self.frame_deadline+=FRAME_CYCLES;let target=self.frame_deadline;if self.frame_no>0{self.update_key_irq();let pending=self.read16(0x0400_0200)&self.read16(0x0400_0202);let wake=if self.halt_intr{if self.halt_stop{pending&self.halt_mask}else{0}}else{pending};if wake!=0{self.halted=false;self.halt_intr=false;self.halt_stop=false}if !self.halt_stop{let ds=self.io[4];if ds&8!=0{self.io[0x202]|=1}self.in_vblank=true;self.scanline_override=160;let cmp=self.io[5];if !self.vcount_write_seen(160)&&ds&32!=0&&cmp==160{self.io[0x202]|=4}for ch in 0..4{self.run_dma(ch,1)}self.vblank_callback();self.hardware_irq();self.scanline_override=0xff;self.in_vblank=false}}self.vcount_write_lines=[0;4];let dma_overrun=self.cycles>target;let mut next_irq=self.cycles+64;while self.cycles<target{if self.halted{let next=self.halt_slice_end(target);if self.halt_stop{let delta=next-self.cycles;for n in 0..4{let ctl=self.io[0x102+n*4];if ctl&0x80!=0&&(n==0||ctl&4==0){self.timer_start[n]+=delta}}if self.sio_end!=0{self.sio_end+=delta}}self.cycles=next;self.update_timers();self.hardware_irq()}else{self.step();self.hardware_irq()}if self.cycles>=next_irq{self.update_timers();self.hardware_irq();next_irq=self.cycles+64}}if !dma_overrun{self.cycles=target}self.update_timers();self.hardware_irq();if !self.halt_stop{for y in 0..160{self.scanline_override=y;if !self.vcount_write_seen(y)&&self.io[4]&32!=0&&self.io[5]==y{self.io[0x202]|=4;self.hardware_irq()}self.in_hblank=true;for ch in 0..4{self.run_dma(ch,2)}if self.io[4]&16!=0{self.io[0x202]|=2}self.hardware_irq();self.in_hblank=false;self.scanline_override=y+2;self.in_vblank=y>=158;self.run_dma(3,3);self.hardware_irq();self.in_vblank=false}self.scanline_override=0xff;if self.io[0xdf]&0x38==0x30{self.io[0xdf]&=0x7f}self.hardware_irq();self.render()}let first=self.frame_no==0;self.frame_no+=1;self.audio_phase+=FRAME_CYCLES*32768;let mut n=(self.audio_phase/16_777_216)as usize;self.audio_phase%=16_777_216;if first{n=2048}let start=self.audio_pairs;let end=start+n;self.reserve_audio_pairs(end);if self.halt_stop{self.audio[start*2..end*2].fill(0);self.audio_pairs=end;return}let sc=self.read16(0x0400_0082);let sub=1u64<<((self.io[0x89]>>6)&3);for i in 0..n{let raw=if self.io[0x84]&0x80!=0{self.mixed_sample(sc,sub)}else{[self.dac_clip(0);2]};self.filter_sample(start+i,raw)}self.audio_pairs=end;}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stop_freezes_clocked_hardware() {
        let mut g=Gba::new();
        g.frame_no=3;
        g.fb.fill(0x1234_5678);
        g.io[4]=0x38;
        g.io[0x102]=0x80;
        g.timer_start[0]=g.cycles;
        g.psg_clock=17;
        g.halted=true;
        g.halt_intr=true;
        g.halt_stop=true;
        g.halt_mask=0x3080;
        let timer=g.timer_value(0);
        g.run_frame();
        assert!(g.halted&&g.halt_stop);
        assert_eq!(g.read16(0x0400_0202)&7,0);
        assert!(g.fb.iter().all(|&p|p==0x1234_5678));
        assert_eq!(g.timer_value(0),timer);
        assert_eq!(g.psg_clock,17);
        assert!(g.audio[..g.audio_pairs*2].iter().all(|&s|s==0));
        g.io[0x203]|=0x10;
        g.hardware_irq();
        assert!(g.halted&&g.halt_stop,"disabled wake source must not leave STOP");
        g.io[0x201]|=0x10;
        g.hardware_irq();
        assert!(!g.halted&&!g.halt_stop,"enabled keypad IRQ must leave STOP");
    }

    #[test]
    fn intrwait_uses_and_clears_bios_irq_flags() {
        let mut g=Gba::new();g.r[0]=0;g.r[1]=1;g.io[0x202]=1;
        g.swi(0x04);
        assert_eq!(g.read16(0x0400_0208),1);
        assert!(g.halted,"disabled VBlank source cannot release HALT");
        g.write16(0x0400_0200,1);g.r[0]=0;g.r[1]=1;g.swi(0x04);
        assert!(g.halted,"hardware IF is not the BIOS accumulated interrupt flag");
        g.write16(0x0300_7ff8,1);g.r[0]=0;g.r[1]=1;g.swi(0x04);
        assert!(!g.halted,"an old BIOS interrupt flag returns immediately");
        assert_eq!(g.read16(0x0300_7ff8),0,"returned flags are acknowledged in the BIOS word");
        g.write16(0x0300_7ff8,1);g.r[0]=1;g.r[1]=1;g.swi(0x04);
        assert!(g.halted);assert_eq!(g.read16(0x0300_7ff8),0,"discard requests wait for a new flag");
        g.r[0]=0;g.r[1]=0;g.swi(0x05);
        assert_eq!((g.r[0],g.r[1]),(1,1));

        let mut blocked=Gba::new();blocked.write16(0x0400_0200,1);blocked.io[0x202]=1;blocked.cpsr|=0x80;
        blocked.r[0]=0;blocked.r[1]=1;blocked.swi(0x04);blocked.hardware_irq();
        assert!(blocked.halted&&blocked.halt_intr,"IF alone cannot complete IntrWait when no IRQ handler records a BIOS flag");

        let mut unrelated=Gba::new();unrelated.cpsr=0x1f;unrelated.r[15]=0x0800_0000;unrelated.bank_sp[2]=0x0300_7fa0;
        let code=[0xe59f_0018,0xe590_1000,0xe281_1001,0xe580_1000,0xe59f_000c,0xe3a0_1002,0xe1c0_10b0,0xe12f_ff1e,0x0300_0100,0x0400_0202];
        for(i,&op)in code.iter().enumerate(){unrelated.write32(0x0300_0000+i as u32*4,op)}unrelated.write32(0x0300_7ffc,0x0300_0000);
        unrelated.write16(0x0400_0200,3);unrelated.r[0]=0;unrelated.r[1]=1;unrelated.swi(0x04);unrelated.io[0x202]=2;unrelated.hardware_irq();
        assert_eq!(unrelated.read32(0x0300_0100),1,"unrelated enabled IRQ still runs its handler");
        assert!(unrelated.halted&&unrelated.halt_intr,"unrelated IRQ does not complete the selected wait");
    }

    #[test]
    fn aborted_irq_handler_restores_banked_status_registers() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0800_0000;g.bank_sp[2]=0x0300_7fa0;g.spsr[2]=0xdead_beef;
        g.write32(0x0300_0000,0xeaff_fffe);g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,1);g.write16(0x0400_0208,1);g.io[0x202]=1;
        g.hardware_irq();
        assert_eq!(g.cpsr,0x1f);assert_eq!(g.r[15],0x0800_0000);
        assert_eq!(g.spsr[2],0xdead_beef,"the speculative IRQ entry must not leak into restored guest state");
    }

    #[test]
    fn hardware_irq_runs_bios_wrapper_and_guest_callback() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0800_0000;g.bank_sp[2]=0x0300_7fa0;
        g.write32(0x0300_0000,0xe12f_ff1e); // callback: BX LR
        g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,1);g.write16(0x0400_0208,1);g.io[0x202]=1;
        g.hardware_irq();
        assert_eq!((g.cpsr,g.r[15]),(0x1f,0x0800_0000));
    }

    #[test]
    fn hardware_irq_returns_to_thumb_at_the_interrupted_halfword() {
        let mut g=Gba::new();g.cpsr=0x3f;g.r[15]=0x0800_0002;g.bank_sp[2]=0x0300_7fa0;
        g.write32(0x0300_0000,0xe12f_ff1e);g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,1);g.write16(0x0400_0208,1);g.io[0x202]=1;
        g.hardware_irq();
        assert_eq!(g.cpsr,0x3f);
        assert_eq!(g.r[15],0x0800_0002,"IRQ return must neither skip nor repeat a Thumb instruction");
    }

    #[test]
    fn keypad_empty_mask_matches_hardware_and_or_comparators() {
        let mut g=Gba::new();
        g.write16(0x0400_0132,0xc000);g.update_key_irq();
        assert_ne!(g.read16(0x0400_0202)&0x1000,0,"AND over an empty selection asserts on GBA hardware");
        g.write16(0x0400_0132,0x4000);g.update_key_irq();
        g.write16(0x0400_0202,0x1000);
        assert_eq!(g.read16(0x0400_0202)&0x1000,0,"OR over an empty selection stays clear");
    }

    #[test]
    fn keypad_irq_condition_is_evaluated_on_control_and_if_writes() {
        let mut g=Gba::new();g.keys=1;
        g.write16(0x0400_0132,0x4001);
        assert_ne!(g.read16(0x0400_0202)&0x1000,0,"enabling an already-matched key requests IRQ immediately");
        g.write16(0x0400_0202,0x1000);
        assert_ne!(g.read16(0x0400_0202)&0x1000,0,"a level-active keypad source reasserts after acknowledgement");
        g.keys=0;g.write16(0x0400_0202,0x1000);
        assert_eq!(g.read16(0x0400_0202)&0x1000,0,"acknowledgement sticks once the key condition is false");
    }

    #[test]
    fn halfword_keypad_control_write_is_evaluated_atomically() {
        let mut g=Gba::new();g.keys=1;g.write16(0x0400_0132,0x4001);
        g.keys=2;g.write16(0x0400_0202,0x1000);
        g.write16(0x0400_0132,0xc003);
        assert_eq!(g.read16(0x0400_0202)&0x1000,0,"new AND mode must not transiently use the old OR comparator");
        assert_eq!(g.read16(0x0400_0132),0xc003);
    }

    #[test]
    fn halt_control_reads_zero_in_readable_postflag_fragment() {
        let mut g=Gba::new();g.open_bus=0x7654_3210;
        assert_eq!(g.read8(0x0400_0301),0);
        g.write8(0x0400_0301,0);assert!(g.halted);
        assert_eq!(g.read8(0x0400_0301),0);
        g.write8(0x0400_0300,1);assert_eq!(g.read16(0x0400_0300),1);
    }

    #[test]
    fn unused_upper_io_fragments_read_zero() {
        let mut g=Gba::new();g.open_bus=0xffff_ffff;
        for a in [0x0400_0086,0x0400_008a,0x0400_0136,0x0400_0142,0x0400_015a,0x0400_0206,0x0400_020a,0x0400_0302] {
            g.write16(a,0xffff);
            assert_eq!(g.read16(a),0,"unused halfword at {a:08x} must be zero beside a readable register");
        }
    }

    #[test]
    fn unused_memory_uses_pipeline_value() {
        let mut g=Gba::new();
        g.r[15]=0x0300_0000;
        g.write32(0x0300_0000,0xe1a0_0000);
        g.write32(0x0300_0008,0x4433_2211);
        g.step();
        assert_eq!(g.read32(0x0100_0000),0x4433_2211);
        assert_eq!(g.read8(0x0000_4002),0x33);

        g.r[15]=0x0300_0000;
        g.cpsr|=0x20;
        g.write16(0x0300_0000,0x46c0);
        g.write16(0x0300_0004,0xabcd);
        g.step();
        assert_eq!(g.read32(0x1000_0000),0x4433_abcd);

        g.r[15]=0x0200_0000;
        g.write16(0x0200_0000,0x46c0);
        g.write16(0x0200_0004,0x5678);
        g.step();
        assert_eq!(g.read32(0x1000_0000),0x5678_5678);
        assert_eq!(g.read32(0x0400_0400),0x5678_5678);
        assert_eq!(g.read32(0x0400_0800),g.memctl);
        assert_eq!(g.read32(0x0400_00e0),0x5678_5678);
        assert_eq!(g.read32(0x0400_0110),0x5678_5678);
        assert_eq!(g.read32(0x0400_0304),0x5678_5678);
        g.write32(0x0401_0800,0x0e00_0021);
        assert_eq!(g.read32(0x04ff_0800),0x0e00_0021);
    }

    #[test]
    fn thumb_iwram_prefetch_retains_data_load_bus_half() {
        let mut g=Gba::new();g.cpsr|=0x20;g.r[15]=0x0300_0000;g.r[1]=0x0200_0100;
        g.write16(0x0300_0000,0x6808); // ldr r0,[r1]
        g.write16(0x0300_0002,0x46c0); // nop
        g.write16(0x0300_0006,0xabcd);
        g.write32(0x0200_0100,0x4433_2211);
        g.step();
        assert_eq!(g.r[0],0x4433_2211);
        assert_eq!(g.open_bus,0x4433_2211,"the load replaces the old prefetch bus value");
        g.step();
        assert_eq!(g.open_bus,0xabcd_2211,"the following unaligned Thumb fetch retains loaded OldLO");
        assert_eq!(g.read32(0x1000_0000),0xabcd_2211);
    }

    #[test]
    fn empty_gamepak_exposes_halfword_address() {
        let g=Gba::new();
        assert_eq!(g.read16(0x0800_2468),0x1234);
        assert_eq!(g.read16(0x0a00_2468),0x1234);
        assert_eq!(g.read32(0x0c00_2468),0x1235_1234);
    }

    #[test]
    fn gamepak_tail_is_address_bus_or_famicom_mirror() {
        let mut g=Gba::new();g.rom_len=0x100;g.rom[0]=0x5a;
        assert_eq!(g.read16(0x0800_0100),0x0080);
        assert_eq!(g.read16(0x0a00_0100),0x0080);
        g.rom[0xac]=b'F';
        assert_eq!(g.read8(0x0800_0100),0x5a);
        assert_eq!(g.read8(0x0c00_0100),0x5a);
    }

    #[test]
    fn gamepak_gpio_obeys_control_direction_and_bus_width() {
        let mut g=Gba::new();
        g.has_gpio=true;g.rom_len=0x1000;
        g.rom[0xc4]=0xaa;g.rom[0xc5]=0xbb;
        assert_eq!(g.read16(0x0800_00c4),0xbbaa);
        g.write8(0x0800_00c8,1);
        assert_eq!(g.gpio_ctrl,0,"byte writes on ROM bus are ignored");
        g.write16(0x0800_00c8,1);
        g.write16(0x0a00_00c6,5);
        g.write16(0x0c00_00c4,15);
        assert_eq!(g.read16(0x0800_00c4),5);
        assert_eq!(g.read16(0x0a00_00c6),5);
        assert_eq!(g.read16(0x0c00_00c8),1);
        g.write16(0x0800_00c8,0);
        assert_eq!(g.read16(0x0800_00c4),0xbbaa);
    }

    #[test]
    fn cartridge_peripherals_only_see_driven_gpio_edges() {
        let mut g=Gba::new();g.has_gpio=true;g.has_rtc=true;g.rom_len=0x1000;
        g.write16(0x0800_00c8,1);g.write16(0x0800_00c6,2); // serial data only
        g.write16(0x0800_00c4,6);g.write16(0x0800_00c4,7);
        assert_eq!(g.rtc_cmd_bits,0,"input-configured CS and clock pins cannot clock the RTC");

        g.write16(0x0800_00c4,0);g.write16(0x0800_00c6,7);
        g.write16(0x0800_00c4,1);g.write16(0x0800_00c4,5);
        g.write16(0x0800_00c4,6);g.write16(0x0800_00c4,7);
        assert_eq!(g.rtc_cmd_bits,1,"driven clock and CS pins deliver an RTC command bit");
    }

    #[test]
    fn boktai_solar_sensor_counts_clock_edges_and_resets() {
        let mut g=Gba::new();g.has_gpio=true;g.has_solar=true;g.rom_len=0x1000;
        g.write16(0x0800_00c8,1);g.write16(0x0800_00c6,7);
        g.write16(0x0800_00c4,2);g.write16(0x0800_00c4,0);
        for _ in 0..127{g.write16(0x0800_00c4,1);g.write16(0x0800_00c4,0)}
        assert_eq!(g.read16(0x0800_00c4)&8,0);
        g.write16(0x0800_00c4,1);
        assert_eq!(g.read16(0x0800_00c4)&8,8);
        g.write16(0x0800_00c4,2);
        assert_eq!(g.read16(0x0800_00c4)&8,0);
        assert_eq!(g.rtc_cmd_bits,0,"solar GPIO traffic must not clock an absent RTC");
    }

    #[test]
    fn tilt_cartridge_exposes_centered_ready_sample() {
        let mut g=Gba::new();g.has_tilt=true;g.save_kind=3;
        g.write8(0x0e00_8000,0x55);assert_eq!(g.read8(0x0e00_8300)&0x80,0,"half-issued sampling command reports ADC busy");
        g.write8(0x0e00_8100,0xaa);
        assert_eq!(g.read8(0x0e00_8200),0x92);
        assert_eq!(g.read8(0x0e00_8300),0x83);
        assert_eq!(g.read8(0x0e00_8400),0xa0);
        assert_eq!(g.read8(0x0e00_8500),0x03);
        assert_eq!(g.sram[0x8000],0xff,"sensor commands do not alias SRAM");
    }

    #[test]
    fn warioware_gyro_streams_neutral_sample_and_tracks_rumble() {
        let mut g=Gba::new();g.has_gpio=true;g.has_gyro=true;g.has_rumble=true;g.rom_len=0x1000;
        g.rtc_sio=1;g.write16(0x0800_00c8,1);g.write16(0x0800_00c6,0);
        assert_eq!(g.read16(0x0800_00c4)&2,0,"gyro-only cartridges must not expose RTC serial data");
        g.write16(0x0800_00c6,0x0b);
        g.write16(0x0800_00c4,3);g.write16(0x0800_00c4,2);
        let mut sample=0u16;
        for _ in 0..16{
            sample=(sample<<1)|((g.read16(0x0800_00c4)>>2)&1);
            g.write16(0x0800_00c4,0);g.write16(0x0800_00c4,2);
        }
        assert_eq!(sample,0x06c0);
        g.write16(0x0800_00c4,0x0a);assert!(g.rumble_on);
        g.write16(0x0800_00c4,0x02);assert!(!g.rumble_on);
    }

    #[test]
    fn drill_dozer_enables_rumble_without_inventing_a_gyro() {
        let mut rom=vec![0;0x100];rom[0xac..0xaf].copy_from_slice(b"V49");
        assert_eq!(Gba::detect_peripherals(&rom),(false,false,false,false,true));
        rom[0xad..0xaf].copy_from_slice(b"XY");
        assert_eq!(Gba::detect_peripherals(&rom),(false,false,false,false,true),"V is the documented rumble cartridge type, independent of short title");
        let mut g=Gba::new();g.has_gpio=true;g.has_rumble=true;g.rom_len=0x1000;
        g.write16(0x0800_00c8,1);g.write16(0x0800_00c6,8);g.write16(0x0800_00c4,8);
        assert!(g.rumble_on);assert_eq!(g.gyro_bits,0);
        g.write16(0x0800_00c4,0);assert!(!g.rumble_on);
    }

    #[test]
    fn rtc_accepts_gba_commands_and_turns_bus_around() {
        fn begin(g:&mut Gba){g.write16(0x0800_00c6,7);g.write16(0x0800_00c4,1);g.write16(0x0800_00c4,5)}
        fn send(g:&mut Gba,v:u8){for bit in 0..8{let d=4|(((v>>bit)&1)<<1);g.write16(0x0800_00c4,d as u16);g.write16(0x0800_00c4,(d|1)as u16)}}
        fn read(g:&mut Gba)->u8{g.write16(0x0800_00c6,5);let mut v=0;for bit in 0..8{g.write16(0x0800_00c4,4);g.write16(0x0800_00c4,5);v|=((g.read16(0x0800_00c4)>>1)as u8&1)<<bit}v}
        let mut g=Gba::new();g.has_gpio=true;g.has_rtc=true;g.rom_len=0x1000;g.write16(0x0800_00c8,1);
        begin(&mut g);send(&mut g,0x63);assert_eq!(read(&mut g),0x40);g.write16(0x0800_00c4,0);
        begin(&mut g);send(&mut g,0x62);send(&mut g,0x48);g.write16(0x0800_00c4,0);
        begin(&mut g);send(&mut g,0x63);assert_eq!(read(&mut g),0x48);g.write16(0x0800_00c4,0);
        begin(&mut g);send(&mut g,0xc6);assert_eq!(read(&mut g),0x48);
        g.rtc_control=0x40;g.rtc_regs=[0x00,0x02,0x28,0,0xa3,0x59,0x59];
        g.rtc_set_cycle=0;g.cycles=16_777_216;
        assert_eq!(g.rtc_now_regs(),[0x00,0x02,0x29,1,0x00,0x00,0x00]);
        g.reset();
        assert_eq!(g.rtc_now_regs(),[0x00,0x02,0x29,1,0x00,0x00,0x00]);
        assert_eq!(g.rtc_control,0x40);
        g.cycles=16_777_216;let before=g.rtc_now_regs();g.swi(0x26);
        assert_eq!(g.rtc_now_regs(),before);
        g.rtc_control=0;g.rtc_regs=[0,1,1,0,0x80,0,0];g.rtc_set_cycle=g.cycles;
        assert_eq!(g.rtc_now_regs()[4],0x80,"GBA cart RTC moves PM to bit 7");
        g.rtc_control=0x6a;g.rtc_regs=[0x26,7,11,3,9,8,7];
        g.rtc_start_command(0x61);
        assert_eq!(g.rtc_control,0);assert_eq!(g.rtc_regs,[0,1,1,0,0,0,0]);
    }

    #[test]
    fn rtc_twelve_hour_mode_encodes_twelve_oclock_as_zero() {
        let mut g=Gba::new();g.rtc_control=0;g.rtc_regs=[0,1,1,0,0,0,0];
        assert_eq!(g.rtc_bus_regs()[4],0x00);
        g.rtc_regs[4]=0x80;
        assert_eq!(g.rtc_bus_regs()[4],0x80);
    }

    #[test]
    fn rtc_force_irq_strobes_gamepak_interrupt_on_read_or_write() {
        let mut g=Gba::new();
        g.rtc_start_command(0x16);
        assert_ne!(g.read16(0x0400_0202)&0x2000,0);
        g.write16(0x0400_0202,0x2000);
        g.rtc_start_command(0x96);
        assert_ne!(g.read16(0x0400_0202)&0x2000,0);
    }

    #[test]
    fn rtc_power_off_flag_clears_after_control_read() {
        let mut g=Gba::new();g.rtc_control=0x82;
        g.rtc_start_command(0x63);
        assert_eq!(g.rtc_out as u8,0x82);
        assert_eq!(g.rtc_control,0x02);
        g.rtc_start_command(0x63);
        assert_eq!(g.rtc_out as u8,0x02);
    }

    #[test]
    fn rtc_per_minute_irq_is_edge_triggered() {
        let mut g=Gba::new();g.has_rtc=true;g.rtc_control=0x48;g.rtc_regs=[0,1,1,0,0,0,0x59];g.rtc_set_cycle=0;
        g.rtc_irq_minute=g.rtc_minute_key();g.cycles=16_777_216;g.hardware_irq();
        assert_ne!(g.read16(0x0400_0202)&0x2000,0);
        g.write16(0x0400_0202,0x2000);g.hardware_irq();
        assert_eq!(g.read16(0x0400_0202)&0x2000,0,"the RTC must not continuously reassert within one minute");
        g.rtc_control&=!8;g.cycles+=60*16_777_216;g.hardware_irq();
        g.rtc_control|=8;g.hardware_irq();
        assert_eq!(g.read16(0x0400_0202)&0x2000,0,"enabling the IRQ after a disabled boundary is not a new clock edge");
    }

    #[test]
    fn rtc_mode_switch_preserves_absolute_hour() {
        let mut g=Gba::new();g.rtc_control=0;g.rtc_regs=[0,1,1,0,0x81,0,0];
        g.rtc_set_control(0x40);
        assert_eq!(g.rtc_bus_regs()[4],0x93,"1 PM becomes 13h plus PM status");
        g.rtc_set_control(0);
        assert_eq!(g.rtc_bus_regs()[4],0x81,"13h becomes 1 PM");
    }

    #[test]
    fn bios_protection_latches_prefetched_opcode() {
        let mut g=Gba::new();
        g.r[15]=0;
        g.cpsr&=!0x20;
        g.step();
        assert_eq!(g.bios_latch,Gba::raw_bios32(8));
        g.r[15]=0x0800_0000;
        assert_eq!(g.read32(0),Gba::raw_bios32(8));
    }

    #[test]
    fn bios_copy_rejects_bios_source_and_fastset_rounds_up() {
        let mut g=Gba::new();
        g.write32(0x0200_0100,0xdead_beef);
        g.r[0]=0;g.r[1]=0x0200_0100;g.r[2]=0x0400_0001;
        g.swi(0x0b);
        assert_eq!(g.read32(0x0200_0100),0xdead_beef);
        assert_eq!(g.r[0],0);

        for i in 0..8{g.write32(0x0200_0200+i*4,0x1000+i)}
        g.r[0]=0x0200_0200;g.r[1]=0x0200_0300;g.r[2]=1;
        g.swi(0x0c);
        for i in 0..8{assert_eq!(g.read32(0x0200_0300+i*4),0x1000+i)}
        assert_eq!((g.r[0],g.r[1]),(0x0200_0200,0x0200_0300),"CpuFastSet restores its working registers");

        g.write16(0x0200_0400,0x55aa);
        g.r[0]=0x0200_0400;g.r[1]=0x0200_0500;g.r[2]=0x0100_0003;
        g.swi(0x0b);
        for i in 0..3{assert_eq!(g.read16(0x0200_0500+i*2),0x55aa)}
        assert_eq!((g.r[0],g.r[1]),(0x0200_0400,0x0200_0506),"CpuSet exposes its advanced destination but not a fill source");
        g.write32(0x0200_0400,0xaabb_ccdd);
        g.r[0]=0x0200_0401;g.r[1]=0x0200_0500;g.r[2]=0x0400_0001;
        g.swi(0x0b);
        assert_eq!(g.read32(0x0200_0500),0xaabb_ccdd);
        g.r[0]=0x0200_0401;g.r[1]=0x0200_0500;g.r[2]=0x0500_0001;
        g.swi(0x0b);
        assert_eq!(g.read32(0x0200_0500),0xddaa_bbcc,"word fill uses rotating LDR rather than aligned LDM");
        g.write16(0x0200_0400,0x1122);
        g.r[0]=0x0200_0401;g.r[1]=0x0200_0500;g.r[2]=1;
        g.swi(0x0b);
        assert_eq!(g.read16(0x0200_0500),0x0011,"odd LDRH rotates before STRH truncates the value");
        g.write32(0x0200_0600,0x1234_5678);
        g.r[0]=0xffff_ffff;g.r[1]=0x0200_0600;g.r[2]=0;g.swi(0x0b);
        assert_eq!(g.read32(0x0200_0600),0x1234_5678);

        g.write16(0x0200_0600,0xffff);
        g.r[0]=0xffff_ffff;g.r[1]=0x0200_0600;g.r[2]=0x0100_0002;g.swi(0x0b);
        assert_eq!(g.read16(0x0200_0600),g.read16(0x0200_0602),"fill reuses its single source access");
        assert_eq!(g.r[1],0x0200_0604,"fill near the address-space end is not rejected as an imaginary wrapping copy");
    }

    #[test]
    fn bit_unpack_applies_offset_and_expands_lsb_first() {
        fn unpack(g:&mut Gba,src:u8,sw:u8,dw:u8,off:u32)->u32{
            g.write8(0x0200_0100,src);
            g.write16(0x0200_0200,1);g.write8(0x0200_0202,sw);g.write8(0x0200_0203,dw);
            g.write32(0x0200_0204,off);g.write32(0x0200_0300,0xdead_beef);
            g.r[0]=0x0200_0100;g.r[1]=0x0200_0300;g.r[2]=0x0200_0200;g.swi(0x10);
            g.read32(0x0200_0300)
        }
        let mut g=Gba::new();
        assert_eq!(unpack(&mut g,0xe4,2,8,0),0x0302_0100);
        assert_eq!(unpack(&mut g,0xe4,2,8,5),0x0807_0600);
        assert_eq!(unpack(&mut g,0xe4,2,8,0x8000_0005),0x0807_0605);
        assert_eq!(unpack(&mut g,0x21,4,16,0),0x0002_0001);
        assert_eq!(unpack(&mut g,0xff,3,8,0),0xdead_beef,"invalid source width is ignored");
    }

    #[test]
    fn bios_copy_uses_cpu_read_side_effects() {
        let mut g=Gba::new();
        g.io[0x150]=0x34;g.io[0x151]=0x12;g.io[0x158]=8;
        g.r[0]=0x0400_0150;g.r[1]=0x0200_0100;g.r[2]=1;
        g.swi(0x0b);
        assert_eq!(g.read16(0x0200_0100),0x1234);
        assert_eq!(g.io[0x158]&8,0,"CpuSet's BIOS load acknowledges JOY_RECV");

        g.io[0x129]=0x30;g.io[0x128]=0x40;
        g.r[0]=0x0400_0128;g.r[1]=0x0200_0100;g.r[2]=1;
        g.swi(0x0b);
        assert_ne!(g.read16(0x0200_0100)&0x40,0);
        assert_eq!(g.io[0x128]&0x40,0,"CpuSet's BIOS load acknowledges UART errors");
    }

    #[test]
    fn obj_affine_uses_bios_fixed_point_truncation() {
        let mut g=Gba::new();let s=0x0200_0100;let d=0x0200_0200;
        assert_eq!([Gba::bios_sin(0),Gba::bios_sin(1),Gba::bios_sin(2),Gba::bios_sin(64)],[0,804,1608,32767]);
        assert_eq!([Gba::bios_sin(128),Gba::bios_sin(192),Gba::bios_sin(255)],[0,-32768,-804]);
        g.write16(s,0x0100);g.write16(s+2,0x0100);g.write16(s+4,0x0200);
        g.r[0]=s;g.r[1]=d;g.r[2]=1;g.r[3]=2;g.swi(0x0f);
        assert_eq!([g.read16(d),g.read16(d+2),g.read16(d+4),g.read16(d+6)],[255,12,(-12i16)as u16,255]);
        assert_eq!((g.r[0],g.r[1]),(s,d),"BIOS restores affine input pointers");
    }

    #[test]
    fn bg_affine_uses_reciprocal_scale_and_bios_rotation_signs() {
        let mut g=Gba::new();let s=0x0200_0100;let d=0x0200_0200;
        g.write32(s,1000);g.write32(s+4,2000);g.write16(s+8,2);g.write16(s+10,3);
        g.write16(s+12,0x0100);g.write16(s+14,0x0100);g.write16(s+16,0x4000);
        g.r[0]=s;g.r[1]=d;g.r[2]=1;g.swi(0x0e);
        assert_eq!([g.read16(d),g.read16(d+2),g.read16(d+4),g.read16(d+6)],[0,255,(-255i16)as u16,0]);
        assert_eq!((g.read32(d+8),g.read32(d+12)),(235,2510));
        assert_eq!((g.r[0],g.r[1],g.r[2]),(s,d,1));

        g.write32(d,0xdead_beef);g.write16(s+12,0);g.swi(0x0e);
        assert_eq!(g.read32(d),0xdead_beef,"zero scale skips the destination entry");
    }

    #[test]
    fn bios_arctan_inputs_are_signed_low_halfwords() {
        let mut g=Gba::new();g.r[0]=0x0000_ffff;g.r[1]=0;g.swi(0x0a);
        assert_eq!(g.r[0],0x8000,"zero-extended -1 lies on the negative X axis");
        g.r[0]=0;g.r[1]=0x1234_ffff;g.swi(0x0a);
        assert_eq!(g.r[0],0xc000,"only the signed low halfword is an input");
        g.r[0]=0x0000_c000;g.swi(0x09);
        assert!((g.r[0]as i32)<0);
    }

    #[test]
    fn bios_sqrt_is_exact_at_integer_boundaries() {
        assert_eq!(Gba::bios_sqrt(0),0);
        assert_eq!(Gba::bios_sqrt(65535u32.pow(2)),65535);
        assert_eq!(Gba::bios_sqrt(u32::MAX),65535);
        assert_eq!(Gba::bios_sqrt(1_000_000),1000);
        assert_eq!(Gba::bios_sqrt(999_999),999);
    }

    #[test]
    fn bios_division_by_zero_returns_stub_bios_results() {
        let mut div=Gba::new();div.r[0]=(-1234i32)as u32;div.r[1]=0;div.r[3]=0xdead_beef;div.swi(0x06);
        assert_eq!((div.r[0],div.r[1],div.r[3]),(0,(-1234i32)as u32,0));

        let mut arm=Gba::new();arm.r[0]=0;arm.r[1]=5678;arm.r[3]=0xdead_beef;arm.swi(0x07);
        assert_eq!((arm.r[0],arm.r[1],arm.r[3]),(0,5678,0));
    }

    #[test]
    fn midi_key_to_freq_reproduces_bios_readback_identity() {
        let mut g=Gba::new();
        for i in 0..0x4000u32 {
            g.r[0]=i.wrapping_sub(((i&3)+1)|3);g.r[1]=168;g.r[2]=0;g.swi(0x1f);
            assert_eq!((g.r[0].wrapping_mul(2)>>24)as u8,BIOS[i as usize],"BIOS byte {i:04x}");
        }
    }

    #[test]
    fn huffman_children_are_relative_to_even_node_address() {
        let mut g=Gba::new();let s=0x0200_0100;
        g.write32(s,0x0000_0428);g.write8(s+4,2);
        for (i,v) in [0,0,0,0x80,0x5a,0xa5].into_iter().enumerate(){g.write8(s+5+i as u32,v)}
        g.write32(s+12,0xaa00_0000);
        g.r[0]=s;g.r[1]=0x0600_0000;g.swi(0x13);
        assert_eq!(g.read32(0x0600_0000),0x5a5a_5a5a);
    }

    #[test]
    fn bios_decompression_calls_restore_input_registers() {
        for swi in [0x11,0x12,0x14,0x15,0x16,0x17,0x18] {
            let mut g=Gba::new();let s=0x0200_0100;let d=0x0200_0200;
            g.write32(s,0);g.r[0]=s;g.r[1]=d;g.r[2]=0x2222_2222;g.r[3]=0x3333_3333;
            g.swi(swi);
            assert_eq!(&g.r[..4],&[s,d,0x2222_2222,0x3333_3333],"SWI {swi:02x}");
        }
    }

    #[test]
    fn lz77_vram_cannot_reference_pending_byte() {
        let mut g=Gba::new();let s=0x0200_0100;let d=0x0600_0000;
        g.write32(s,0x0000_0410);g.write8(s+4,0x40);g.write8(s+5,0x7a);
        g.write8(s+6,0);g.write8(s+7,0);g.write32(d,0x4433_2211);
        g.r[0]=s;g.r[1]=d;g.swi(0x12);
        assert_eq!(g.read32(d),0x3311_117a);
    }

    #[test]
    fn lz77_wram_backreference_can_read_before_destination() {
        let mut g=Gba::new();let s=0x0200_0100;let d=0x0200_0300;
        g.write32(s,0x0000_0310);g.write8(s+4,0x80);
        g.write8(s+5,0);g.write8(s+6,0);g.write8(d-1,0x5a);
        g.r[0]=s;g.r[1]=d;g.swi(0x11);
        assert_eq!([g.read8(d),g.read8(d+1),g.read8(d+2)],[0x5a;3]);
    }

    #[test]
    fn zero_period_disables_channel_one_sweep() {
        let mut g=Gba::new();
        g.write8(0x0400_0084,0x80);
        g.write8(0x0400_0060,1);
        g.write8(0x0400_0063,0xf0);
        g.write16(0x0400_0064,0x8600);
        assert!(g.psg_active[0],"disabled sweep must not overflow on trigger");
        for tick in 1..=16 {g.psg_clock=tick*256-1;g.clock_psg()}
        assert!(g.psg_active[0]);
        assert_eq!(g.psg_sweep_freq,0x600);
    }

    #[test]
    fn sound_channel_clear_stops_direct_sound_without_resetting_its_clock() {
        let mut g=Gba::new();
        g.fifo_a.extend([1,2,3]);g.fifo_b.extend([-1,-2]);
        g.fifo_hold=[7,-8];g.fifo_phase=[123,456];
        g.psg_active=[true,true];g.wave_active=true;g.noise_active=true;
        g.io[0xc6]=0x40;g.io[0xc7]=0xb6;
        g.swi(0x1e);
        assert!(g.fifo_a.is_empty()&&g.fifo_b.is_empty());
        assert_eq!(g.fifo_hold,[0;2]);
        assert_eq!(g.fifo_phase,[123,456],"clearing channels does not restart their selected timers");
        assert_eq!(g.psg_active,[true,true]);assert!(g.wave_active&&g.noise_active);
        assert_eq!(g.io16_raw(0xc6),0xb640,"the caller retains ownership of DMA configuration");
    }

    #[test]
    fn frame_audio_counts_follow_reference_fractional_phase() {
        let mut g=Gba::new();g.reset();g.halted=true;g.halt_intr=true;g.halt_stop=true;
        let mut counts=Vec::new();
        for _ in 0..10{g.run_frame();counts.push(g.audio_pairs);g.audio_pairs=0}
        assert_eq!(&counts[..5],&[2048,549,549,548,549]);
        assert_eq!(counts.iter().sum::<usize>(),6986);
        for _ in 10..30{g.run_frame();counts.push(g.audio_pairs);g.audio_pairs=0}
        assert_eq!(counts.iter().sum::<usize>(),17_959);
    }

    #[test]
    fn noise_uses_documented_unipolar_polynomial_sequence() {
        let mut g=Gba::new();g.io[0x84]=0x80;g.io[0x80]=0;g.io[0x81]=0x88;
        g.io[0x7c]=0x41;g.noise_active=true;g.noise_lfsr=0x4000;
        g.noise_output=false;g.psg_env_vol[3]=15;
        for _ in 0..29{assert_eq!(g.noise_sample(),(7680,7680))}
        assert_eq!(g.noise_sample(),(0,0));
    }

    #[test]
    fn noise_trigger_uses_gba_polynomial_counter_seeds() {
        let mut g=Gba::new();g.write8(0x0400_0084,0x80);g.write8(0x0400_0079,0xf0);
        g.write16(0x0400_007c,0x8000);
        assert_eq!(g.noise_lfsr,0x4000);assert!(g.noise_active);
        g.write16(0x0400_007c,0x8008);
        assert_eq!(g.noise_lfsr,0x40);assert!(!g.noise_output);
    }

    #[test]
    fn psg_triggers_start_at_hardware_phase_and_latency() {
        let mut pulse=Gba::new();pulse.reset();pulse.write8(0x0400_0084,0x80);
        pulse.write8(0x0400_0062,0x80);pulse.write8(0x0400_0063,0xf0); // 50% duty
        pulse.write16(0x0400_0064,0x8700);
        assert_eq!(pulse.psg_phase[0],4u64<<29);
        assert_eq!(pulse.irq_cb,6);

        let mut noise=Gba::new();noise.reset();noise.write8(0x0400_0084,0x80);
        noise.write8(0x0400_0079,0xf0);noise.write16(0x0400_007c,0x8041);
        assert_eq!(noise.irq_cb,26);
    }

    #[test]
    fn tone_and_wave_dacs_are_unipolar_and_full_scale() {
        let mut g=Gba::new();g.io[0x84]=0x80;
        g.io[0x80]=0;g.io[0x81]=0x11;g.io[0x62]=0x80;g.psg_active[0]=true;g.psg_env_vol[0]=15;
        assert_eq!(g.psg_sample(),(7680,7680));
        g.psg_phase[0]=3u64<<30;
        assert_eq!(g.psg_sample(),(0,0));
        g.io[0x81]=0x44;g.io[0x70]=0x80;g.io[0x73]=0x20;g.wave_ram[0]=0xf0;g.wave_active=true;
        assert_eq!(g.wave_sample(),(7680,7680));
        g.io[0x73]=0x80;
        assert_eq!(g.wave_sample(),(5760,5760));
    }

    #[test]
    fn channel_two_uses_its_own_frequency_register() {
        let mut g=Gba::new();g.io[0x84]=0x80;g.psg_active[1]=true;
        g.io[0x68]=0x80;g.io[0x69]=0xf0;g.io[0x6a]=0;g.io[0x6b]=0;
        g.io[0x6c]=0x00;g.io[0x6d]=0x04; // frequency 1024
        g.psg_sample();
        assert_eq!(g.psg_phase[1],1<<24,"channel 2 frequency lives at SOUND2CNT_H, not the unused register at 0x6A");
    }

    #[test]
    fn wave_ram_accesses_hidden_bank_and_two_bank_playback_alternates() {
        let mut g=Gba::new();g.write8(0x0400_0084,0x80);
        g.write8(0x0400_0070,0x40); // playback bank 1, CPU-visible bank 0
        g.write8(0x0400_0090,0xab);
        assert_eq!(g.wave_ram[0],0xab);assert_eq!(g.wave_ram[16],0);
        assert_eq!(g.read8(0x0400_0090),0xab);
        g.write8(0x0400_0070,0x20); // playback bank 0 first, 64-sample mode
        g.wave_ram[0]=0x10;g.wave_ram[16]=0x20;g.wave_active=true;g.io[0x70]|=0x80;
        g.io[0x73]=0x20;g.io[0x81]=0x44;g.io[0x74]=0;g.io[0x75]=0;
        g.wave_phase=0;let first=g.wave_sample();
        g.wave_phase=32u64<<32;let second=g.wave_sample();
        assert!(first.0<second.0,"64-sample playback starts with selected bank then switches banks");
    }

    #[test]
    fn psg_length_loads_on_length_write_not_every_trigger() {
        let mut g=Gba::new();g.write8(0x0400_0084,0x80);
        g.write8(0x0400_0062,60);g.write8(0x0400_0063,0xf0);
        assert_eq!(g.psg_length[0],4);
        g.write8(0x0400_0065,0xc0);g.psg_clock=127;g.clock_psg();
        assert_eq!(g.psg_length[0],3);
        g.write8(0x0400_0065,0xc0);
        assert_eq!(g.psg_length[0],3,"retrigger preserves a live counter");
        g.write8(0x0400_0062,62);
        assert_eq!(g.psg_length[0],2,"length write reloads immediately");
    }

    #[test]
    fn dispcnt_cgb_bit_is_bios_write_only() {
        let mut g=Gba::new();
        g.r[15]=0x0800_0000;g.write8(0x0400_0000,8);
        assert_eq!(g.read8(0x0400_0000)&8,0);
        g.r[15]=0x100;g.write8(0x0400_0000,8);
        assert_ne!(g.read8(0x0400_0000)&8,0);
        g.r[15]=0x0800_0000;g.write8(0x0400_0000,0);
        assert_ne!(g.read8(0x0400_0000)&8,0);
    }

    #[test]
    fn semitransparent_obj_uses_brightness_without_second_target() {
        let mut g=Gba::new();
        for n in 0..128{g.write16(0x0700_0000+n*8,0x0200)}
        g.write16(0x0700_0000,0x0400);
        g.write16(0x0700_0002,0);g.write16(0x0700_0004,0);
        g.write16(0x0601_0000,0x1111);g.write16(0x0500_0202,0x0010);
        g.write16(0x0400_0000,0x1000);
        g.write16(0x0400_0050,0x0090);g.write16(0x0400_0054,16);
        g.render();
        assert_eq!(g.fb[0],0xffff_ffff);
    }

    #[test]
    fn backdrop_does_not_alpha_blend_with_itself() {
        let mut g=Gba::new();
        g.write16(0x0500_0000,0x001f);
        g.write16(0x0400_0050,0x2020|0x0040);
        g.write16(0x0400_0052,0);
        g.render();
        assert_eq!(g.fb[0],Gba::rgba(0x001f));
    }

    #[test]
    fn bitmap_background_ignores_affine_overflow_wrap_bit() {
        let mut g=Gba::new();
        g.write16(0x0400_000c,0x2000);
        g.write16(0x0400_0020,0x0100);g.write16(0x0400_0026,0x0100);
        g.write32(0x0400_0028,240<<8);
        g.write16(0x0600_0000,0x1234);
        assert_eq!(g.bitmap_bg_pixel(3,0,0,0),None);
        g.write32(0x0400_0028,239<<8);
        assert_eq!(g.bitmap_bg_pixel(3,0,0,0),Some((0,0)));
    }

    #[test]
    fn mode_four_palette_zero_is_opaque() {
        let mut g=Gba::new();
        g.write16(0x0400_0020,0x0100);g.write16(0x0400_0026,0x0100);
        g.write16(0x0500_0000,0x1234);
        assert_eq!(g.bitmap_bg_pixel(4,0,0,0),Some((0x1234,0)));
        g.write8(0x0600_0000,1);g.write16(0x0500_0002,0x5678);
        assert_eq!(g.bitmap_bg_pixel(4,0,0,0),Some((0x5678,0)));
        g.write16(0x0600_0000,0);
        assert_eq!(g.bitmap_bg_pixel(3,0,0,0),Some((0,0)));
    }

    #[test]
    fn text_background_character_fetches_cannot_leak_obj_vram() {
        let mut g=Gba::new();
        g.write16(0x0400_0008,0x008c); // 8bpp, character base 3, map base 0
        g.write16(0x0600_0000,255);g.vram[0xffc0]=1;g.write16(0x0500_0002,0x03e0);
        assert_eq!(g.text_bg_pixel(0,0,0),Some((0x03e0,0)));
        g.write16(0x0600_0000,256);g.vram[0x10000]=1;
        assert_eq!(g.text_bg_pixel(0,0,0),None);

        g.write16(0x0400_0008,0x000c); // 4bpp, character base 3
        g.write16(0x0600_0000,512);g.vram[0x10000]=1;
        assert_eq!(g.text_bg_pixel(0,0,0),None);
    }

    #[test]
    fn text_background_screen_maps_can_cross_into_obj_vram() {
        let mut g=Gba::new();
        g.write16(0x0400_0008,0x5f00); // 512x256, screen base 31
        g.write16(0x0400_0010,256);
        g.write16(0x0601_0000,1); // second screen block crosses the 64K boundary
        g.vram[0x20]=1;g.write16(0x0500_0002,0x03e0);
        assert_eq!(g.text_bg_pixel(0,0,0),Some((0x03e0,0)));
    }

    #[test]
    fn affine_background_map_fetches_past_bg_vram_read_zero() {
        let mut g=Gba::new();
        g.write16(0x0400_000c,0xdf00); // 1024x1024, screen base 31
        g.write16(0x0400_0020,0x0100);g.write16(0x0400_0026,0x0100);
        g.write32(0x0400_002c,128<<8);
        g.write16(0x0601_0000,1); // inaccessible affine map byte
        g.vram[..64].fill(2);g.vram[64..128].fill(1);
        g.write16(0x0500_0002,0x03e0);g.write16(0x0500_0004,0x7c00);
        assert_eq!(g.affine_bg_pixel(2,0,0),Some((0x7c00,0)),"inaccessible map data selects tile zero");
    }

    #[test]
    fn lone_text_bg_invalid_tiles_repeat_their_map_entry() {
        let mut g=Gba::new();g.write16(0x0400_0000,0x0100);
        g.write16(0x0400_0008,3<<2); // character base 3
        g.write16(0x0600_0000,0x0200); // tile 512: repeated bytes 00,02
        g.write16(0x0500_0004,0x7c00);
        assert_eq!(g.text_bg_pixel(0,0,0),None);
        assert_eq!(g.text_bg_pixel(0,2,0),Some((0x7c00,0)),
            "GBA invalid character data repeats the 16-bit map entry");
        assert_eq!(g.text_bg_pixel(0,3,0),None);

        g.write16(0x0400_0008,(3<<2)|0x80);
        assert_eq!(g.text_bg_pixel(0,1,0),Some((0x7c00,0)),
            "8bpp invalid tiles alternate the map entry's low and high bytes");

        g.write16(0x0400_0000,0x0901); // mode 1 has no BG3
        assert_eq!(g.text_bg_pixel(0,1,0),Some((0x7c00,0)),
            "unavailable BG enable bits do not participate in display-bus fetches");

        g.write16(0x0400_0000,0x0300);
        assert_eq!(g.text_bg_pixel(0,1,0),None,
            "the simple striped quirk applies only with one enabled BG");
    }

    #[test]
    fn dma_internal_pointers_wrap_to_channel_bus_width() {
        let mut g=Gba::new();
        g.write16(0x07ff_fffe,0x55aa);
        g.write32(0x0400_00b0,0x07ff_fffe);g.write32(0x0400_00b4,0x0200_0000);
        g.write16(0x0400_00b8,2);g.write16(0x0400_00ba,0x8000);
        assert_eq!(g.read16(0x0200_0000),0x55aa);
        assert_eq!(g.read16(0x0200_0002),u16::from_le_bytes([BIOS[0],BIOS[1]]));
        assert_eq!(g.dma_src_cur[0],2);
    }

    #[test]
    fn prohibited_dma_source_mode_cancels_without_transferring() {
        let mut g=Gba::new();
        for i in 0..3 {g.write16(0x0200_0000+i*2,0x1100+i as u16)}
        for i in 0..3 {g.write16(0x0300_0000+i*2,0xaaaa)}
        g.write32(0x0400_00d4,0x0200_0000);g.write32(0x0400_00d8,0x0300_0000);
        g.write16(0x0400_00dc,3);let before=g.cycles;g.write16(0x0400_00de,0x8180);
        assert_eq!([g.read16(0x0300_0000),g.read16(0x0300_0002),g.read16(0x0300_0004)],[0xaaaa;3]);
        assert_eq!(g.read16(0x0400_00de)&0x8000,0,"hardware clears enable on the rejected request");
        assert_eq!(g.read16(0x0400_0202)&0x0800,0,"a rejected transfer does not raise its completion IRQ");
        assert_eq!(g.cycles,before,"no DMA bus cycles are consumed");

        g.write16(0x0400_00de,0x9180);
        assert_ne!(g.read16(0x0400_00de)&0x8000,0,"a delayed invalid transfer remains armed until its request");
        g.run_dma(3,1);
        assert_eq!(g.read16(0x0400_00de)&0x8000,0,"the VBlank request rejects and disarms the channel");
        assert_eq!([g.read16(0x0300_0000),g.read16(0x0300_0002),g.read16(0x0300_0004)],[0xaaaa;3]);
    }

    #[test]
    fn hblank_dma_to_oam_obeys_free_interval_and_forced_blank() {
        let mut g=Gba::new();g.write16(0x0200_0000,0x55aa);
        g.write32(0x0400_00b0,0x0200_0000);g.write32(0x0400_00b4,0x0700_0000);g.write16(0x0400_00b8,1);
        g.write16(0x0400_00ba,0xa000);g.run_dma(0,2);
        assert_eq!(g.read16(0x0700_0000),0);
        g.write16(0x0400_0000,0x80);g.write16(0x0400_00ba,0);g.write16(0x0400_00ba,0xa000);g.run_dma(0,2);
        assert_eq!(g.read16(0x0700_0000),0x55aa,"forced blank opens OAM during HBlank");
        g.write16(0x0700_0000,0);g.write16(0x0400_0000,0x20);g.write16(0x0400_00ba,0);g.write16(0x0400_00ba,0xa000);g.run_dma(0,2);
        assert_eq!(g.read16(0x0700_0000),0x55aa);
    }

    #[test]
    fn batched_hblank_exposes_active_scanline_and_status() {
        let mut g=Gba::new();g.cycles=FRAME_CYCLES-1;
        g.io[5]=37;g.scanline_override=37;g.in_hblank=true;
        assert_eq!(g.read8(0x0400_0006),37);
        assert_ne!(g.read8(0x0400_0004)&2,0);
        assert_ne!(g.read8(0x0400_0004)&4,0);
        g.scanline_override=38;
        assert_eq!(g.read8(0x0400_0004)&4,0);
        g.scanline_override=160;g.in_hblank=false;g.in_vblank=true;
        assert_eq!(g.read8(0x0400_0006),160);
        assert_ne!(g.read8(0x0400_0004)&1,0);
        g.scanline_override=226;
        assert_ne!(g.read8(0x0400_0004)&1,0);
        g.scanline_override=227;
        assert_eq!(g.read8(0x0400_0004)&1,0,"VBlank status clears on the final hidden scanline");
        g.scanline_override=0xff;g.in_hblank=false;g.in_vblank=false;
        assert_eq!(g.read8(0x0400_0006),227);
        assert_eq!(g.read8(0x0400_0004)&1,0);
    }

    #[test]
    fn hblank_status_rises_after_the_post_draw_gap() {
        let mut g=Gba::new();
        g.cycles=959;assert_eq!(g.read8(0x0400_0004)&2,0);
        g.cycles=960;assert_eq!(g.read8(0x0400_0004)&2,0,"drawing completion is not HBlank entry");
        g.cycles=1005;assert_eq!(g.read8(0x0400_0004)&2,0);
        g.cycles=1006;assert_ne!(g.read8(0x0400_0004)&2,0);
        g.cycles=1231;assert_ne!(g.read8(0x0400_0004)&2,0);
        g.cycles=1232;assert_eq!(g.read8(0x0400_0004)&2,0);
    }

    #[test]
    fn dispstat_write_requests_newly_matching_vcount_irq_atomically() {
        let mut g=Gba::new();g.scanline_override=42;g.io[5]=42;
        g.write16(0x0400_0004,0x2b20);
        assert_eq!(g.read16(0x0400_0202)&4,0,"a halfword write must not compare the new enable against the old setting");
        g.write8(0x0400_0005,42);
        assert_ne!(g.read16(0x0400_0202)&4,0,"changing VCOUNT setting to the current line raises the enabled source");
        g.write16(0x0400_0202,4);g.write16(0x0400_0004,0x2b20);
        g.write16(0x0400_0004,0x2a20);
        assert_ne!(g.read16(0x0400_0202)&4,0,"an atomic DISPSTAT write also evaluates its final comparator state");
        g.write16(0x0400_0202,4);g.write16(0x0400_0004,0x2a20);
        assert_eq!(g.read16(0x0400_0202)&4,0,"rewriting an already-active comparator does not create another edge");
        g.scanline_override=170;g.write16(0x0400_0004,0xa920);g.write8(0x0400_0005,170);
        assert_ne!(g.read16(0x0400_0202)&4,0);g.write16(0x0400_0202,4);
        g.scanline_override=171;g.write8(0x0400_0005,171);
        assert_ne!(g.read16(0x0400_0202)&4,0);g.write16(0x0400_0202,4);
        assert!(g.vcount_write_seen(170)&&g.vcount_write_seen(171));
        g.scanline_override=160;g.in_vblank=true;g.vblank_callback();
        assert_eq!(g.read16(0x0400_0202)&4,0,"deferred scanline callbacks must not duplicate any write-generated edge");
    }

    #[test]
    fn line_160_coalesces_vblank_and_vcount_into_one_irq_entry() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0800_0000;g.bank_sp[2]=0x0300_7fa0;
        let code=[0xe59f_0018,0xe590_1000,0xe281_1001,0xe580_1000,0xe59f_000c,0xe3a0_1005,0xe1c0_10b0,0xe12f_ff1e,0x0300_0100,0x0400_0202];
        for (i,&op) in code.iter().enumerate(){g.write32(0x0300_0000+i as u32*4,op)}
        g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,5);g.write16(0x0400_0208,1);
        g.write16(0x0400_0004,0xa028); // VBlank+VCOUNT IRQ, compare 160
        g.frame_no=1;g.halted=true;g.run_frame();
        assert_eq!(g.read32(0x0300_0100),1);
        assert_eq!(g.read16(0x0400_0202)&5,0);
    }

    #[test]
    fn hblank_dma_completion_irq_is_serviced_each_scanline() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0800_0000;g.bank_sp[2]=0x0300_7fa0;
        let code=[0xe59f_0018,0xe590_1000,0xe281_1001,0xe580_1000,0xe59f_000c,0xe3a0_1c01,0xe1c0_10b0,0xe12f_ff1e,0x0300_0100,0x0400_0202];
        for (i,&op) in code.iter().enumerate(){g.write32(0x0300_0000+i as u32*4,op)}
        g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,0x0100);g.write16(0x0400_0208,1);
        g.write32(0x0400_00b0,0x0300_0200);g.write32(0x0400_00b4,0x0500_0000);
        g.write16(0x0400_00b8,1);g.write16(0x0400_00ba,0xe200);
        g.frame_no=1;g.halted=true;g.run_frame();
        assert_eq!(g.read32(0x0300_0100),160);
        assert_eq!(g.read16(0x0400_0202)&0x0100,0);
    }

    #[test]
    fn hblank_irq_occurs_on_visible_and_hidden_scanlines() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0300_0200;g.bank_sp[2]=0x0300_7fa0;g.write32(0x0300_0200,0xeaff_fffe);
        let code=[0xe59f_0018,0xe590_1000,0xe281_1001,0xe580_1000,0xe59f_000c,0xe3a0_1002,0xe1c0_10b0,0xe12f_ff1e,0x0300_0100,0x0400_0202];
        for (i,&op) in code.iter().enumerate(){g.write32(0x0300_0000+i as u32*4,op)}
        g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,2);g.write16(0x0400_0208,1);g.write16(0x0400_0004,0x0010);
        g.frame_no=1;g.halted=true;g.run_frame();
        assert_eq!(g.read32(0x0300_0100),228);
        assert_eq!(g.read16(0x0400_0202)&2,0);
    }

    #[test]
    fn hidden_hblank_irq_disable_takes_effect_on_next_line() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0300_0200;g.bank_sp[2]=0x0300_7fa0;g.write32(0x0300_0200,0xeaff_fffe);
        let code=[0xe59f_0024,0xe590_1000,0xe281_1001,0xe580_1000,0xe59f_0018,0xe3a0_1000,0xe1c0_10b0,0xe59f_0010,0xe3a0_1002,0xe1c0_10b0,0xe12f_ff1e,0x0300_0100,0x0400_0004,0x0400_0202];
        for (i,&op) in code.iter().enumerate(){g.write32(0x0300_0000+i as u32*4,op)}
        g.write32(0x0300_7ffc,0x0300_0000);g.write16(0x0400_0200,2);g.write16(0x0400_0208,1);g.write16(0x0400_0004,0x10);
        g.scanline_override=160;g.in_vblank=true;g.vblank_callback();
        assert_eq!(g.read32(0x0300_0100),1);assert_eq!(g.read16(0x0400_0004)&16,0);
    }

    #[test]
    fn hidden_vcount_compare_is_raised_by_its_scanline_callback() {
        let mut g=Gba::new();
        g.write16(0x0400_0004,0xaa20); // compare line 170, VCOUNT IRQ enabled
        g.scanline_override=160;g.in_vblank=true;g.vblank_callback();
        assert_ne!(g.read16(0x0400_0202)&4,0);
        assert_eq!(g.scanline_override,160);
    }

    #[test]
    fn hidden_vcount_handler_precedes_same_lines_hblank_irq() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0300_0200;g.bank_sp[2]=0x0300_7fa0;
        g.write32(0x0300_0200,0xeaff_fffe);
        let code=[0xe59f_0014,0xe3a0_1000,0xe1c0_10b0,0xe59f_000c,0xe3a0_1006,0xe1c0_10b0,0xe12f_ff1e,0x0400_0004,0x0400_0202];
        for (i,&op) in code.iter().enumerate(){g.write32(0x0300_0000+i as u32*4,op)}
        g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,4);g.write16(0x0400_0208,1);
        g.write16(0x0400_0004,0xaa30); // HBlank+VCOUNT IRQ, compare line 170
        g.scanline_override=160;g.in_vblank=true;g.vblank_callback();
        assert_eq!(g.read16(0x0400_0004)&0x30,0);
        assert_eq!(g.read16(0x0400_0202)&6,0,"the handler disables same-line HBlank before its edge");
    }

    #[test]
    fn prohibited_display_modes_use_bitmap_obj_vram_boundary() {
        for mode in [6u8,7] {
            let mut g=Gba::new();g.io[0]=mode;
            g.write8(0x0601_0000,0x5a);
            assert_eq!(g.read16(0x0601_0000),0x5a5a,"lower bitmap VRAM accepts byte writes");
            g.write8(0x0601_4000,0xa5);
            assert_eq!(g.read16(0x0601_4000),0,"OBJ VRAM rejects byte writes");
            assert!(!g.hblank_dma_write_blocked(0x0601_0000));
            assert!(g.hblank_dma_write_blocked(0x0601_4000));
        }
    }

    #[test]
    fn dma_stalls_cpu_for_source_destination_and_internal_cycles() {
        let mut g=Gba::new();
        g.write32(0x0400_00b0,0x0200_0000);
        g.write32(0x0400_00b4,0x0300_0000);
        g.write16(0x0400_00b8,2);
        let before=g.cycles;
        g.write16(0x0400_00ba,0x8000);
        assert_eq!(g.cycles-before,10,"two halfwords cost (3+1)*2 bus cycles plus 2 internal");
    }

    #[test]
    fn frame_does_not_rewind_cycles_after_oversized_vblank_dma() {
        let mut g=Gba::new();g.frame_no=1;g.halted=true;
        g.write32(0x0400_00d4,0x0200_0000);
        g.write32(0x0400_00d8,0x0600_0000);
        g.write16(0x0400_00dc,0); // DMA3 maximum count
        g.write16(0x0400_00de,0x9400); // VBlank, word, enable
        g.run_frame();
        assert!(g.cycles>FRAME_CYCLES,"a transfer longer than one frame cannot move time backward");
    }

    #[test]
    fn repeating_hblank_dma_debt_reduces_the_next_cpu_window() {
        let mut g=Gba::new();g.frame_no=1;g.halted=true;
        g.write32(0x0400_00b0,0x0300_0000);
        g.write32(0x0400_00b4,0x0500_0000);
        g.write16(0x0400_00b8,1);
        g.write16(0x0400_00ba,0xa200); // HBlank, repeat, halfword
        g.run_frame();
        assert_eq!(g.frame_deadline,FRAME_CYCLES);
        assert_eq!(g.cycles-g.frame_deadline,160*4);
        g.run_frame();
        assert_eq!(g.frame_deadline,FRAME_CYCLES*2);
        assert_eq!(g.cycles-g.frame_deadline,160*4,"prior DMA debt is repaid before granting CPU time");
    }

    #[test]
    fn dma3_video_capture_honors_count_width_and_address_mode() {
        let mut g=Gba::new();
        for i in 0..4 {g.write16(0x0200_0000+i*2,0x1100+i as u16)}
        g.write32(0x0400_00d4,0x0200_0000);g.write32(0x0400_00d8,0x0300_0000);
        g.write16(0x0400_00dc,3);g.write16(0x0400_00de,0xb000);
        g.run_dma(3,3);
        assert_eq!([g.read16(0x0300_0000),g.read16(0x0300_0002),g.read16(0x0300_0004)],[0x1100,0x1101,0x1102]);
        assert_eq!(g.read16(0x0300_0006),0);
    }

    #[test]
    fn dma_cannot_access_cpu_only_gamepak_save_bus() {
        let mut g=Gba::new();g.save_kind=3;g.sram[0]=0xaa;g.sram[1]=0xbb;
        g.write16(0x0200_0000,0x1234);
        g.write32(0x0400_00d4,0x0200_0000);g.write32(0x0400_00d8,0x0e00_0000);
        g.write16(0x0400_00dc,1);g.write16(0x0400_00de,0x8000);
        assert_eq!(&g.sram[..2],&[0xaa,0xbb],"DMA writes cannot reach SRAM/flash");

        g.open_bus=0x7654_3210;
        g.write32(0x0400_00d4,0x0e00_0000);g.write32(0x0400_00d8,0x0300_0000);
        g.write16(0x0400_00dc,1);g.write16(0x0400_00de,0x8000);
        assert_eq!(g.read16(0x0300_0000),0x3210,"DMA reads see the internal bus rather than save data");
    }

    #[test]
    fn dma1_and_dma2_sources_can_read_gamepak_rom() {
        for base in [0xbcu32,0xc8] {
            let mut g=Gba::new();g.rom_len=4;g.rom[..4].copy_from_slice(&[0x11,0x22,0x33,0x44]);
            g.write32(0x0400_0000+base,0x0800_0000);g.write32(0x0400_0000+base+4,0x0300_0000);
            g.write16(0x0400_0000+base+8,1);g.write16(0x0400_0000+base+10,0x8000);
            assert_eq!(g.read16(0x0300_0000),0x2211,"28-bit DMA source channels can access cartridge ROM");
        }
    }

    #[test]
    fn dma3_gamepak_drq_waits_for_external_request() {
        let mut g=Gba::new();g.write16(0x0200_0000,0x55aa);
        g.write32(0x0400_00d4,0x0200_0000);g.write32(0x0400_00d8,0x0300_0000);
        g.write16(0x0400_00dc,1);g.write16(0x0400_00de,0xb800);
        assert_eq!(g.read16(0x0300_0000),0);
        assert_ne!(g.io[0xdf]&0x80,0,"DRQ DMA remains armed while the cartridge request is absent");
        g.frame_no=3;g.halted=true;g.run_frame();
        assert_ne!(g.io[0xdf]&0x80,0,"video-capture shutdown must not disarm Game Pak DRQ");
        g.write16(0x0400_00de,0);g.write16(0x0400_00de,0x8000);
        assert_eq!(g.read16(0x0300_0000),0x55aa);
    }

    #[test]
    fn sound_fifo_requests_dma_when_consumption_reaches_sixteen_bytes() {
        let mut g=Gba::new();
        g.write8(0x0400_0084,0x80);
        for i in 0..4 {g.write32(0x0200_0000+i*4,0x2020_2020+i)}
        g.write32(0x0400_00bc,0x0200_0000);g.write32(0x0400_00c0,0x0400_00a0);
        g.fifo_a.extend((0..17).map(|v|v as i8));
        g.write16(0x0400_00c4,1);g.write16(0x0400_00c6,0xb600);
        g.pop_sound_fifo(0);
        assert_eq!(g.fifo_hold[0],0);
        assert_eq!(g.fifo_a.len(),32,"the 17th-to-16th byte transition requests four FIFO words");
        assert_eq!(g.dma_src_cur[1],0x0200_0010);
    }

    #[test]
    fn higher_priority_sound_dma_can_deassert_shared_fifo_request() {
        let mut g=Gba::new();
        for (base,src) in [(0xbcu32,0x0200_0000),(0xc8,0x0200_0100)] {
            g.write32(0x0400_0000+base,src);g.write32(0x0400_0000+base+4,0x0400_00a0);
            g.write16(0x0400_0000+base+8,1);g.write16(0x0400_0000+base+10,0xb600);
        }
        g.fifo_a.extend((0..17).map(|v|v as i8));g.io[0x84]=0x80;
        g.pop_sound_fifo(0);
        assert_eq!(g.fifo_a.len(),32);assert_eq!(g.dma_src_cur[1],0x0200_0010);
        assert_eq!(g.dma_src_cur[2],0x0200_0100,"DMA2 must remain pending after DMA1 fills the shared FIFO");
    }

    #[test]
    fn sound_dma_completion_irq_is_serviced_at_fifo_refill() {
        let mut g=Gba::new();g.cpsr=0x1f;g.r[15]=0x0800_0000;g.bank_sp[2]=0x0300_7fa0;
        let code=[0xe59f_0018,0xe590_1000,0xe281_1001,0xe580_1000,0xe59f_000c,0xe3a0_1c02,0xe1c0_10b0,0xe12f_ff1e,0x0300_0100,0x0400_0202];
        for (i,&op) in code.iter().enumerate(){g.write32(0x0300_0000+i as u32*4,op)}
        g.write32(0x0300_7ffc,0x0300_0000);
        g.write16(0x0400_0200,0x0200);g.write16(0x0400_0208,1);g.write8(0x0400_0084,0x80);
        g.write32(0x0400_00bc,0x0300_0200);g.write32(0x0400_00c0,0x0400_00a0);
        g.write16(0x0400_00c4,1);g.write16(0x0400_00c6,0xf600);
        g.write16(0x0400_0202,0x0200);g.fifo_a.push_back(0);
        g.pop_sound_fifo(0);
        assert_eq!(g.read32(0x0300_0100),1);
        assert_eq!(g.read16(0x0400_0202)&0x0200,0);
    }

    #[test]
    fn enabling_sound_dma_waits_for_fifo_timer_request() {
        let mut g=Gba::new();
        g.write8(0x0400_0084,0x80);
        for i in 0..4 {g.write32(0x0200_0000+i*4,0x0403_0201+i*0x0404_0404)}
        g.write32(0x0400_00bc,0x0200_0000);g.write32(0x0400_00c0,0x0400_00a0);
        g.write16(0x0400_00c4,1);g.write16(0x0400_00c6,0xb600);
        assert!(g.fifo_a.is_empty());
        g.pop_sound_fifo(0);
        assert_eq!(g.fifo_a.len(),16);
        assert_eq!(g.fifo_a.front(),Some(&1));
        assert_eq!(g.dma_src_cur[1],0x0200_0010);
    }

    #[test]
    fn sound_fifo_dma_without_repeat_runs_once_and_disarms() {
        let mut g=Gba::new();g.write8(0x0400_0084,0x80);
        for i in 0..4 {g.write32(0x0200_0000+i*4,0x0403_0201+i*0x0404_0404)}
        g.write32(0x0400_00bc,0x0200_0000);g.write32(0x0400_00c0,0x0400_00a0);
        g.write16(0x0400_00c4,1);g.write16(0x0400_00c6,0xb400); // special timing, no repeat
        assert!(g.fifo_a.is_empty(),"arming DMA alone does not generate a FIFO request");
        g.pop_sound_fifo(0);
        assert_eq!(g.fifo_a.len(),16,"the first FIFO request still transfers four words");
        assert_eq!(g.dma_src_cur[1],0x0200_0010);
        assert_eq!(g.io[0xc7]&0x80,0,"without repeat the first burst disarms the channel");
    }

    #[test]
    fn powered_off_sound_does_not_issue_fifo_dma_requests() {
        let mut g=Gba::new();
        g.write32(0x0400_00bc,0x0200_0000);g.write32(0x0400_00c0,0x0400_00a0);
        g.write16(0x0400_00c4,1);g.write16(0x0400_00c6,0xb600);
        assert!(g.fifo_a.is_empty());
        assert_eq!(g.dma_src_cur[1],0x0200_0000);
        g.write8(0x0400_0084,0x80);
        assert!(g.fifo_a.is_empty(),"master enable alone does not clock the FIFO");
        assert_eq!(g.dma_src_cur[1],0x0200_0000);
        g.pop_sound_fifo(0);
        assert_eq!(g.fifo_a.len(),16,"the next timer-driven pop requests DMA");
        assert_eq!(g.dma_src_cur[1],0x0200_0010);
        g.write8(0x0400_0084,0x80);
        assert_eq!(g.fifo_a.len(),16,"rewriting an enabled master is not another request edge");
        assert_eq!(g.dma_src_cur[1],0x0200_0010);
    }

    #[test]
    fn powered_fifo_reset_waits_for_timer_before_requesting_dma() {
        let mut g=Gba::new();g.write8(0x0400_0084,0x80);
        for i in 0..8{g.write32(0x0200_0000+i*4,0x0403_0201+i*0x0404_0404)}
        g.write32(0x0400_00bc,0x0200_0000);g.write32(0x0400_00c0,0x0400_00a0);
        g.write16(0x0400_00c4,1);g.write16(0x0400_00c6,0xb600);
        for _ in 0..4{g.write32(0x0400_00a0,0)}
        assert_eq!(g.fifo_a.len(),16);assert_eq!(g.dma_src_cur[1],0x0200_0000);
        g.fifo_phase[0]=123;g.write8(0x0400_0083,8);
        assert!(g.fifo_a.is_empty());assert_eq!(g.dma_src_cur[1],0x0200_0000);
        assert_eq!(g.fifo_phase[0],123);
        g.pop_sound_fifo(0);
        assert_eq!(g.fifo_a.len(),16);assert_eq!(g.dma_src_cur[1],0x0200_0010);
    }

    #[test]
    fn arm_block_transfers_charge_each_bus_access() {
        let mut g=Gba::new();g.r[0]=0x0300_0000;g.r[1]=1;g.r[2]=2;g.r[15]=0x0800_0000;
        let before=g.cycles;g.step_arm(0xe880_0006);
        assert_eq!(g.cycles-before,13);
        g.r[0]=0x0300_0000;let before=g.cycles;g.step_arm(0xe890_0006);
        assert_eq!(g.cycles-before,12);
    }

    #[test]
    fn arm_block_transfer_rejects_pc_base_register() {
        for op in [0xe8af_0001,0xe8bf_0001] { // STMIA/LDMIA pc!,{r0}
            let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[0]=0x1234_5678;g.r[15]=0x0300_0100;g.bank_sp[5]=0x0300_7f80;
            g.write32(0x0300_0108,0xaabb_ccdd);let cycles=g.cycles;
            g.step_arm(op);
            assert_eq!(g.read32(0x0300_0108),0xaabb_ccdd);assert_eq!(g.r[0],0x1234_5678);assert_eq!(g.cycles,cycles+2);
            assert_eq!(g.spsr[5],0x0000_001f);assert_eq!(g.r[14],0x0300_0104);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn empty_arm_block_list_uses_sixteen_word_address_span() {
        let base=0x0200_0100;
        for (op,addr,target,newbase) in [
            (0xe8b0_0000,base,0x0300_0100,base+0x40),
            (0xe9b0_0000,base+4,0x0300_0200,base+0x40),
            (0xe830_0000,base-0x3c,0x0300_0300,base-0x40),
            (0xe930_0000,base-0x40,0x0300_0400,base-0x40),
        ] {
            let mut g=Gba::new();g.r[0]=base;g.r[15]=0x0800_0000;
            g.write32(addr,target);g.step_arm(op);
            assert_eq!(g.r[15],target);assert_eq!(g.r[0],newbase);
        }
    }

    #[test]
    fn arm_stm_user_bank_with_pc_still_uses_user_sp() {
        let mut g=Gba::new();g.cpsr=0x13;g.r[15]=0x0800_0000;
        g.r[0]=0x0200_0100;g.r[13]=0x2222_2222;g.bank_sp[0]=0x1111_1111;
        g.step_arm(0xe8c0_a000); // STMIA r0, {r13,pc}^
        assert_eq!(g.read32(0x0200_0100),0x1111_1111);
        assert_eq!(g.read32(0x0200_0104),0x0800_000c);
    }

    #[test]
    fn arm_user_bank_block_transfers_suppress_writeback() {
        let mut store=Gba::new();store.cpsr=0x13;store.r[15]=0x0800_0000;
        store.r[0]=0x0200_0100;store.r[13]=0x2222_2222;store.bank_sp[0]=0x1111_1111;
        store.step_arm(0xe8e0_2000); // STMIA r0!, {r13}^
        assert_eq!(store.read32(0x0200_0100),0x1111_1111);
        assert_eq!(store.r[0],0x0200_0100);

        let mut load=Gba::new();load.cpsr=0x13;load.r[15]=0x0800_0000;
        load.r[0]=0x0200_0100;load.r[13]=0x2222_2222;load.bank_sp[0]=0x1111_1111;
        load.write32(0x0200_0100,0x3333_3333);
        load.step_arm(0xe8f0_2000); // LDMIA r0!, {r13}^
        assert_eq!(load.bank_sp[0],0x3333_3333);
        assert_eq!(load.r[13],0x2222_2222);
        assert_eq!(load.r[0],0x0200_0100);
    }

    #[test]
    fn arm_block_transfer_base_in_list_uses_armv4_rules() {
        let mut first=Gba::new();first.r[1]=0x0300_0101;first.r[2]=0xaaaa_5555;first.r[15]=0x0800_0000;
        first.step_arm(0xe8a1_0006); // STMIA r1!,{r1,r2}
        assert_eq!(first.read32(0x0300_0100),0x0300_0101,"first-listed base stores its old value");
        assert_eq!(first.read32(0x0300_0104),0xaaaa_5555);
        assert_eq!(first.r[1],0x0300_0109,"writeback retains unaligned low address bits");

        let mut later=Gba::new();later.r[0]=0x1111_2222;later.r[1]=0x0300_0200;later.r[15]=0x0800_0000;
        later.step_arm(0xe8a1_0003); // STMIA r1!,{r0,r1}
        assert_eq!(later.read32(0x0300_0204),0x0300_0208,"non-first base stores the updated value on ARMv4");

        let mut load=Gba::new();load.r[1]=0x0300_0301;load.r[15]=0x0800_0000;
        load.write32(0x0300_0300,0x7777_8888);load.step_arm(0xe8b1_0002); // LDMIA r1!,{r1}
        assert_eq!(load.r[1],0x7777_8888,"loaded base suppresses ARMv4 writeback");
    }

    #[test]
    fn arm_single_load_same_base_and_destination_suppresses_writeback() {
        let mut post=Gba::new();post.r[0]=0x0300_0100;post.r[15]=0x0800_0000;
        post.write32(0x0300_0100,0x1234_5678);post.step_arm(0xe490_0004); // LDR r0,[r0],#4
        assert_eq!(post.r[0],0x1234_5678,"post-index word load wins over writeback");

        let mut pre=Gba::new();pre.r[0]=0x0300_0200;pre.r[15]=0x0800_0000;
        pre.write32(0x0300_0204,0x89ab_cdef);pre.step_arm(0xe5b0_0004); // LDR r0,[r0,#4]!
        assert_eq!(pre.r[0],0x89ab_cdef,"pre-index word load wins over writeback");

        let mut half=Gba::new();half.r[0]=0x0300_0300;half.r[15]=0x0800_0000;
        half.write16(0x0300_0302,0x55aa);half.step_arm(0xe1f0_00b2); // LDRH r0,[r0,#2]!
        assert_eq!(half.r[0],0x55aa,"pre-index halfword load wins over writeback");
    }

    #[test]
    fn arm_preindexed_store_same_base_and_source_stores_old_base() {
        let mut g=Gba::new();g.r[0]=0x0300_0400;g.r[15]=0x0800_0000;
        g.write32(0x0300_0404,0xaaaa_aaaa);
        g.step_arm(0xe5a0_0004); // STR r0,[r0,#4]!
        assert_eq!(g.read32(0x0300_0404),0x0300_0400,"store data is sampled before writeback");
        assert_eq!(g.r[0],0x0300_0404);
    }

    #[test]
    fn arm_single_transfer_pc_writeback_refills_the_pipeline() {
        let expected=Gba::new();
        let word_cycles=expected.data_cycles(0x0800_0008,true)+1
            +expected.arm_refill_cycle(0x0800_000c);
        let mut word=Gba::new();word.r[15]=0x0800_0000;
        word.step_arm(0xe49f_0004); // LDR r0,[pc],#4
        assert_eq!(word.r[15],0x0800_000c,"post-index writeback to pc is a branch");
        assert_eq!(word.cycles,word_cycles,"pc writeback pays the target refill");

        let mut literal=Gba::new();literal.r[15]=0x0800_0000;literal.rom_len=16;
        literal.rom[8..10].copy_from_slice(&0x5678u16.to_le_bytes());
        literal.step_arm(0xe1df_00b0); // LDRH r0,[pc]
        assert_eq!(literal.r[0],0x5678,"non-writing pc-relative halfword loads are valid on ARMv4");
        assert_eq!(literal.r[15],0x0800_0004);

        let mut half=Gba::new();half.r[15]=0x0800_0000;
        half.step_arm(0xe0df_00b2); // LDRH r0,[pc],#2
        assert_eq!(half.cpsr&31,0x1b,"writeback to the halfword-transfer pc base is unpredictable");
        assert_eq!(half.r[15],4);
    }

    #[test]
    fn unsigned_long_multiply_does_not_sign_compress_multiplier() {
        let run=|op:u32|{let mut g=Gba::new();g.r[2]=7;g.r[3]=u32::MAX;g.r[15]=0x0300_0000;g.step_arm(op);g.cycles};
        assert_eq!(run(0xe081_0392),5,"UMULL counts all four nonzero multiplier bytes");
        assert_eq!(run(0xe0c1_0392),2,"SMULL may early-terminate an all-sign-bit multiplier");
    }

    #[test]
    fn thumb_multiply_timing_uses_incoming_destination_operand() {
        let mut g=Gba::new();g.r[0]=0x100;g.r[1]=0x0100_0000;g.r[15]=0x0300_0000;
        g.step_thumb(0x4348); // MULS r0,r1: ARM encoding uses old r0 as timing operand Rs
        assert_eq!(g.r[0],0);
        assert_eq!(g.cycles,2);
    }

    #[test]
    fn arm_multiply_flags_preserve_carry_and_overflow() {
        let mut g=Gba::new();g.r[0]=0xffff_ffff;g.r[1]=2;g.r[15]=0x0300_0000;
        g.cpsr=0x3000_001f;
        g.step_arm(0xe010_0190); // MULS r0,r0,r1
        assert_eq!(g.r[0],0xffff_fffe);
        assert_eq!(g.cpsr&0xf000_0000,0xb000_0000,"MULS changes N/Z but leaves C/V untouched");

        g.r[0]=0;g.r[1]=0;g.r[2]=0;g.r[3]=0;g.r[15]=0x0300_0000;g.cpsr=0x3000_001f;
        g.step_arm(0xe033_2190); // MLAS r3,r0,r1,r2
        assert_eq!(g.r[3],0);assert_eq!(g.cpsr&0xf000_0000,0x7000_0000);
    }


    #[test]
    fn block_loads_force_alignment_instead_of_rotating() {
        let mut g=Gba::new();g.write32(0x0300_0000,0x1122_3344);
        g.r[0]=0x0300_0001;g.r[15]=0x0800_0000;g.step_arm(0xe890_0002);
        assert_eq!(g.r[1],0x1122_3344);
        g.r[2]=0x0300_0001;g.r[15]=0x0800_0000;g.step_thumb(0xca02);
        assert_eq!(g.r[1],0x1122_3344);
    }

    #[test]
    fn thumb_cart_block_transfer_pays_pipeline_refill() {
        let mut g=Gba::new();g.r[0]=0x0200_0000;g.r[1]=0x1234_5678;g.r[15]=0x0800_0000;
        g.step_thumb(0xc002); // STMIA r0!, {r1}
        assert_eq!(g.read32(0x0200_0000),0x1234_5678);
        assert_eq!(g.cycles,11,"the EWRAM store and nonsequential cart pipeline refill are both visible");
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;
        g.step_thumb(0xc802); // LDMIA r0!, {r1}
        assert_eq!(g.r[1],0x1234_5678);
        assert_eq!(g.cycles,12,"loads also retain their internal interlock cycle");
        g.cycles=0;g.r[0]=0x89ab_cdef;g.r[13]=0x0200_0010;g.r[15]=0x0800_0000;
        g.step_thumb(0xb401); // PUSH {r0}
        assert_eq!((g.r[13],g.read32(0x0200_000c),g.cycles),(0x0200_000c,0x89ab_cdef,11));
        g.cycles=0;g.r[0]=0;g.r[15]=0x0800_0000;
        g.step_thumb(0xbc01); // POP {r0}
        assert_eq!((g.r[0],g.r[13],g.cycles),(0x89ab_cdef,0x0200_0010,12));
        g.cycles=0;g.r[13]=0x0200_0000;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0101);
        g.step_thumb(0xbd00); // POP {pc}
        assert_eq!((g.r[15],g.r[13],g.cycles),(0x0800_0100,0x0200_0004,14));
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;
        g.step_thumb(0xc000); // STMIA r0!, {}
        assert_eq!((g.read32(0x0200_0000),g.r[0],g.cycles),(0x0800_0004,0x0200_0040,11));
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0101);
        g.step_thumb(0xc800); // LDMIA r0!, {}
        assert_eq!((g.r[15],g.r[0],g.cycles),(0x0800_0100,0x0200_0040,21));
        g.cycles=0;g.r[13]=0x0200_0040;g.r[15]=0x0800_0000;
        g.step_thumb(0xb400); // PUSH {}
        assert_eq!((g.read32(0x0200_0000),g.r[13],g.cycles),(0x0800_0004,0x0200_0000,3));
        g.cycles=0;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0101);
        g.step_thumb(0xbc00); // POP {}
        assert_eq!((g.r[15],g.r[13],g.cycles),(0x0800_0100,0x0200_0040,21));
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[1]=7;g.r[15]=0x0800_0000;
        g.step_thumb(0xc002); // STMIA r0!, {r1}, prefetch enabled
        assert_eq!(g.cycles,5,"the prefetched opcode overlaps the final data cycle");
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;
        g.step_thumb(0xc802); // LDMIA r0!, {r1}, prefetch enabled
        assert_eq!(g.cycles,6);
        g.cycles=0;g.r[13]=0x0200_0010;g.r[0]=1;g.r[15]=0x0800_0000;
        g.step_thumb(0xb401); // PUSH {r0}, prefetch enabled
        assert_eq!(g.cycles,5);
        g.cycles=0;g.r[15]=0x0800_0000;
        g.step_thumb(0xbc01); // POP {r0}, prefetch enabled
        assert_eq!(g.cycles,6);
        g.cycles=0;g.r[13]=0x0200_0000;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0101);
        g.step_thumb(0xbd00); // POP {pc}, prefetch enabled
        assert_eq!(g.cycles,19);
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;
        g.step_thumb(0xc000); // STMIA r0!, {}, prefetch enabled
        assert_eq!(g.cycles,6);
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0101);
        g.step_thumb(0xc800); // LDMIA r0!, {}, prefetch enabled
        assert_eq!(g.cycles,19);
        g.cycles=0;g.r[13]=0x0200_0040;g.r[15]=0x0800_0000;
        g.step_thumb(0xb400); // PUSH {}, prefetch enabled
        assert_eq!(g.cycles,3);
        g.cycles=0;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0101);
        g.step_thumb(0xbc00); // POP {}, prefetch enabled
        assert_eq!(g.cycles,19);
    }

    #[test]
    fn arm_cart_block_store_pays_full_pipeline_refill() {
        let mut g=Gba::new();g.r[0]=0x0200_0000;g.r[1]=0x1234_5678;g.r[15]=0x0800_0000;
        g.step_arm(0xe8a0_0002); // STMIA r0!, {r1}
        assert_eq!(g.read32(0x0200_0000),0x1234_5678);
        assert_eq!(g.cycles,17,"ARM refills both cart pipeline words after a block store");
        g.cycles=0;g.r[0]=0x0200_0000;g.r[1]=0;g.r[15]=0x0800_0000;
        g.step_arm(0xe8b0_0002); // LDMIA r0!, {r1}
        assert_eq!(g.r[1],0x1234_5678);
        assert_eq!(g.cycles,16,"the load interlock overlaps two cycles of the cart refill");
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0100);
        g.step_arm(0xe8b0_8000); // LDMIA r0!, {pc}
        assert_eq!((g.r[15],g.cycles),(0x0800_0100,26));
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0100);
        g.step_arm(0xe8b0_0000); // LDMIA r0!, {}
        assert_eq!((g.r[15],g.r[0],g.cycles),(0x0800_0100,0x0200_0040,37));
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[1]=1;g.r[15]=0x0800_0000;
        g.step_arm(0xe8a0_0002); // STMIA r0!, {r1}, prefetch enabled
        assert_eq!(g.cycles,9);
        g.cycles=0;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;
        g.step_arm(0xe8b0_0002); // LDMIA r0!, {r1}, prefetch enabled
        assert_eq!(g.cycles,9);
    }

    #[test]
    fn prefetched_arm_pc_block_load_depends_on_entry_sequence() {
        let run=|sequential:bool|{let mut g=Gba::new();g.rom[..4].copy_from_slice(&0xe8b0_8000u32.to_le_bytes());g.rom_len=4;g.r[0]=0x0200_0000;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x0800_0100);g.write16(0x0400_0204,0x4000);if sequential{g.last_fetch_pc=0x07ff_fffc;g.last_fetch_thumb=false}g.step();g.cycles};
        assert_eq!((run(true),run(false)),(38,45));
    }

    #[test]
    fn adjacent_thumb_block_load_store_share_refill() {
        let mut g=Gba::new();g.rom[..4].copy_from_slice(&[0x02,0xc8,0x02,0xc2]);g.rom_len=4;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x1234_5678);
        g.step_thumb(0xc802); // LDMIA r0!, {r1}
        g.step_thumb(0xc202); // STMIA r2!, {r1}
        assert_eq!((g.read32(0x0200_0100),g.cycles),(0x1234_5678,20));
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_thumb(0xc802);g.step_thumb(0xc202);
        assert_eq!(g.cycles,10);
        g.write16(0x0400_0204,0);g.rom[..4].copy_from_slice(&[0x02,0xc2,0x02,0xc8]);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_thumb(0xc202);g.step_thumb(0xc802);
        assert_eq!(g.cycles,16);
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_thumb(0xc202);g.step_thumb(0xc802);
        assert_eq!(g.cycles,10);
        g.write16(0x0400_0204,0);g.rom[..4].copy_from_slice(&[0x02,0xc8,0x02,0xca]);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_thumb(0xc802);g.step_thumb(0xca02);
        assert_eq!(g.cycles,21);
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_thumb(0xc802);g.step_thumb(0xca02);
        assert_eq!(g.cycles,11);
        g.write16(0x0400_0204,0);g.rom[..4].copy_from_slice(&[0x02,0xc0,0x02,0xc2]);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_thumb(0xc002);g.step_thumb(0xc202);
        assert_eq!(g.cycles,19);
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_thumb(0xc002);g.step_thumb(0xc202);
        assert_eq!(g.cycles,9);
    }

    #[test]
    fn adjacent_arm_block_load_store_share_refill() {
        let mut g=Gba::new();g.rom[..8].copy_from_slice(&[0x02,0x00,0xb0,0xe8,0x02,0x00,0xa2,0xe8]);g.rom_len=8;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;g.write32(0x0200_0000,0x1234_5678);
        g.step_arm(0xe8b0_0002); // LDMIA r0!, {r1}
        g.step_arm(0xe8a2_0002); // STMIA r2!, {r1}
        assert_eq!((g.read32(0x0200_0100),g.cycles),(0x1234_5678,24));
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8b0_0002);g.step_arm(0xe8a2_0002);
        assert_eq!(g.cycles,9);
        g.write16(0x0400_0204,0);g.rom[..8].copy_from_slice(&[0x02,0x00,0xa2,0xe8,0x02,0x00,0xb0,0xe8]);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8a2_0002);g.step_arm(0xe8b0_0002);
        assert_eq!(g.cycles,22);
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8a2_0002);g.step_arm(0xe8b0_0002);
        assert_eq!(g.cycles,9);
        g.write16(0x0400_0204,0);g.rom[..8].copy_from_slice(&[0x02,0x00,0xb0,0xe8,0x02,0x00,0xb2,0xe8]);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8b0_0002);g.step_arm(0xe8b2_0002);
        assert_eq!(g.cycles,23);
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8b0_0002);g.step_arm(0xe8b2_0002);
        assert_eq!(g.cycles,9);
        g.write16(0x0400_0204,0);g.rom[..8].copy_from_slice(&[0x02,0x00,0xa0,0xe8,0x02,0x00,0xa2,0xe8]);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8a0_0002);g.step_arm(0xe8a2_0002);
        assert_eq!(g.cycles,25);
        g.write16(0x0400_0204,0x4000);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8a0_0002);g.step_arm(0xe8a2_0002);
        assert_eq!(g.cycles,9);
        g.write16(0x0400_0204,0);g.rom[..8].copy_from_slice(&[0x02,0x80,0xa0,0xe8,0x02,0x80,0xa2,0xe8]);g.cycles=0;g.r[0]=0x0200_0000;g.r[2]=0x0200_0100;g.r[15]=0x0800_0000;
        g.step_arm(0xe8a0_8002);g.step_arm(0xe8a2_8002);
        assert_eq!(g.cycles,37);
    }

    #[test]
    fn empty_thumb_push_pop_transfers_pc_and_moves_sp_by_0x40() {
        let mut g=Gba::new();g.r[15]=0x0300_0100;g.r[13]=0x0300_0200;
        g.step_thumb(0xb400);
        assert_eq!(g.r[13],0x0300_01c0);
        assert_eq!(g.read32(0x0300_01c0),0x0300_0104);
        g.write32(0x0300_01c0,0x0300_0401);
        g.r[15]=0x0300_0102;g.step_thumb(0xbc00);
        assert_eq!(g.r[15],0x0300_0400);
        assert_eq!(g.r[13],0x0300_0200);
    }

    #[test]
    fn thumb_block_transfers_charge_bus_accesses_and_load_internal_cycle() {
        let mut push=Gba::new();push.r[13]=0x0300_0100;push.r[0]=1;push.r[1]=2;
        push.step_thumb(0xb403); // PUSH {r0,r1}
        assert_eq!(push.cycles,2);

        let mut pop=Gba::new();pop.r[13]=0x0300_0100;
        pop.write32(0x0300_0100,1);pop.write32(0x0300_0104,2);pop.step_thumb(0xbc03); // POP {r0,r1}
        assert_eq!((pop.r[0],pop.r[1],pop.cycles),(1,2,3));

        let mut stm=Gba::new();stm.r[0]=0x0300_0100;stm.r[1]=1;stm.r[2]=2;
        stm.step_thumb(0xc006); // STMIA r0!,{r1,r2}
        assert_eq!(stm.cycles,2);

        let mut ldm=Gba::new();ldm.r[0]=0x0300_0100;
        ldm.write32(0x0300_0100,1);ldm.write32(0x0300_0104,2);ldm.step_thumb(0xc806); // LDMIA r0!,{r1,r2}
        assert_eq!((ldm.r[1],ldm.r[2],ldm.cycles),(1,2,3));
    }

    #[test]
    fn thumb_stack_and_empty_list_pc_loads_charge_target_refill() {
        let pop=|target:u32|{let mut g=Gba::new();g.r[13]=0x0300_0100;g.write32(g.r[13],target|1);g.step_thumb(0xbd00);g.cycles};
        assert_eq!(pop(0x0300_0200),3);assert_eq!(pop(0x0800_0200),5);
        let empty_ldm=|target:u32|{let mut g=Gba::new();g.r[0]=0x0300_0100;g.write32(g.r[0],target|1);g.step_thumb(0xc800);g.cycles};
        assert_eq!(empty_ldm(0x0300_0200),3);assert_eq!(empty_ldm(0x0800_0200),5);
    }

    #[test]
    fn thumb_multiple_transfer_base_in_list_uses_armv4_rules() {
        let mut first=Gba::new();first.cpsr=0x3f;first.r[1]=0x0300_0101;first.r[2]=0xaaaa_5555;
        first.step_thumb(0xc106); // STMIA r1!,{r1,r2}
        assert_eq!(first.read32(0x0300_0100),0x0300_0101);
        assert_eq!(first.read32(0x0300_0104),0xaaaa_5555);
        assert_eq!(first.r[1],0x0300_0109,"writeback retains the unaligned low address bits");

        let mut later=Gba::new();later.cpsr=0x3f;later.r[0]=0x1111_2222;later.r[1]=0x0300_0200;
        later.step_thumb(0xc103); // STMIA r1!,{r0,r1}
        assert_eq!(later.read32(0x0300_0204),0x0300_0208,"non-first base stores the updated value");

        let mut load=Gba::new();load.cpsr=0x3f;load.r[1]=0x0300_0301;
        load.write32(0x0300_0300,0x7777_8888);load.step_thumb(0xc902); // LDMIA r1!,{r1}
        assert_eq!(load.r[1],0x7777_8888,"loaded base suppresses writeback");
    }

    #[test]
    fn odd_halfword_load_rotates_zero_extended_bus_value() {
        let mut g=Gba::new();g.write16(0x0300_0000,0x1122);
        assert_eq!(g.load16(0x0300_0000),0x0000_1122);
        assert_eq!(g.load16(0x0300_0001),0x2200_0011);
        g.write8(0x0300_0001,0x80);
        assert_eq!(g.load16s(0x0300_0001),0xffff_ff80);
    }

    #[test]
    fn arm_strh_of_pc_stores_pipeline_value_plus_twelve() {
        let mut g=Gba::new();g.r[0]=0x0300_0000;g.r[15]=0x0800_1234;
        g.step_arm(0xe1c0_f0b0);
        assert_eq!(g.read16(0x0300_0000),0x1240);
        g.write16(0x0300_0000,0x1237);g.r[15]=0x0800_0000;
        g.step_arm(0xe1d0_f0b0);
        assert_eq!(g.r[15],0x1234,"halfword load into PC is word-aligned");
    }

    #[test]
    fn branch_exchange_aligns_target_for_selected_state() {
        let mut g=Gba::new();g.r[15]=0x0800_0000;g.r[0]=0x0300_0002;
        g.step_arm(0xe12f_ff10);
        assert_eq!(g.r[15],0x0300_0000);assert_eq!(g.cpsr&0x20,0);
        g.r[15]=0x0800_0000;g.r[0]=0x0300_0003;
        g.step_arm(0xe12f_ff10);
        assert_eq!(g.r[15],0x0300_0002);assert_ne!(g.cpsr&0x20,0);
        g.r[15]=0x0800_0000;g.r[0]=0x0300_0002;g.cpsr|=0x20;
        g.step_thumb(0x4700);
        assert_eq!(g.r[15],0x0300_0000);assert_eq!(g.cpsr&0x20,0);
    }

    #[test]
    fn thumb_bx_uses_the_selected_states_refill_width() {
        let run=|target:u32|{let mut g=Gba::new();g.cpsr=0x3f;g.r[15]=0x0300_0000;g.r[0]=target;g.step_thumb(0x4700);g.cycles};
        assert_eq!(run(0x0801_fffd),3,"Thumb target's second halfword remains before the 128 KiB boundary");
        assert_eq!(run(0x0801_fffc),5,"ARM target's second word crosses the boundary and becomes nonsequential");
    }

    #[test]
    fn taken_branches_charge_the_pipeline_refill_sequential_cycle() {
        let mut arm=Gba::new();arm.r[15]=0x0300_0000;arm.cpsr=0x1f;
        arm.step_arm(0xea00_0000);
        assert_eq!(arm.cycles,1);
        let mut skipped=Gba::new();skipped.r[15]=0x0300_0000;
        skipped.step_arm(0x0a00_0000);
        assert_eq!(skipped.cycles,0,"a failed condition has no pipeline refill");

        let mut thumb=Gba::new();thumb.cpsr|=0x20;thumb.r[15]=0x0300_0000;
        thumb.step_thumb(0xe000);
        assert_eq!(thumb.cycles,1);
        let mut bx=Gba::new();bx.cpsr|=0x20;bx.r[0]=0x0300_0101;bx.r[15]=0x0300_0000;
        bx.step_thumb(0x4700);
        assert_eq!(bx.cycles,1);

        let mut ldr=Gba::new();ldr.r[0]=0x0300_0100;ldr.r[15]=0x0300_0000;ldr.write32(ldr.r[0],0x0300_0200);
        ldr.step_arm(0xe590_f000);
        assert_eq!(ldr.cycles,3,"LDR PC includes data, internal, and refill cycles before the next non-sequential fetch");
        let mut alu=Gba::new();alu.r[0]=0x0300_0200;alu.r[15]=0x0300_0000;
        alu.step_arm(0xe1a0_f000);
        assert_eq!(alu.cycles,1);
    }

    #[test]
    fn thumb_gamepak_branch_refill_obeys_waitcnt() {
        let run=|wait:u16| {
            let mut g=Gba::new();g.rom_len=0x1000;g.cpsr=0x3f;g.r[15]=0x0800_00c0;
            g.rom[0xc0..0xc2].copy_from_slice(&0xe000u16.to_le_bytes());
            g.write16(0x0400_0204,wait);g.step();g.cycles
        };
        assert_eq!(run(0),8,"a default branch uses a five-cycle N fetch and three-cycle S refill");
        assert_eq!(run(0x10),7,"WS0's fast second access shortens only the refill phase");
    }

    #[test]
    fn arm_gamepak_branch_refill_obeys_waitcnt() {
        let run=|wait:u16| {
            let mut g=Gba::new();g.rom_len=0x1000;g.cpsr=0x1f;g.r[15]=0x0800_00c0;
            g.rom[0xc0..0xc4].copy_from_slice(&0xea00_0000u32.to_le_bytes());
            g.write16(0x0400_0204,wait);g.step();g.cycles
        };
        assert_eq!(run(0),11,"ARM fetches N+S and charges the outstanding sequential refill half");
        assert_eq!(run(0x10),9);
    }

    #[test]
    fn reserved_thumb_condition_enters_undefined_mode() {
        let mut g=Gba::new();g.cpsr=0xa000_003f;g.r[13]=0x0300_7f00;g.r[15]=0x0800_0100;g.bank_sp[5]=0x0300_7f80;
        g.step_thumb(0xde00);
        assert_eq!(g.cpsr,0xa000_009b);
        assert_eq!(g.spsr[5],0xa000_003f);
        assert_eq!(g.r[13],0x0300_7f80);assert_eq!(g.r[14],0x0800_0102);assert_eq!(g.r[15],4);
    }

    #[test]
    fn thumb_high_register_operations_read_pc_at_plus_four() {
        let mut mov=Gba::new();mov.cpsr=0x3f;mov.r[15]=0x0800_0100;
        mov.step_thumb(0x4678); // MOV r0,pc
        assert_eq!(mov.r[0],0x0800_0104);
        assert_eq!(mov.r[15],0x0800_0102);

        let mut add=Gba::new();add.cpsr=0x3f;add.r[1]=3;add.r[15]=0x0800_0200;
        add.step_thumb(0x4479); // ADD r1,pc
        assert_eq!(add.r[1],0x0800_0207);

        let mut cmp=Gba::new();cmp.cpsr=0x3f;cmp.r[2]=0x0800_0284;cmp.r[15]=0x0800_0280;
        cmp.step_thumb(0x457a); // CMP r2,pc
        assert_ne!(cmp.cpsr&0x4000_0000,0);

        let mut add_pc=Gba::new();add_pc.cpsr=0x3f;add_pc.r[0]=3;add_pc.r[15]=0x0800_0400;
        add_pc.step_thumb(0x4487); // ADD pc,r0
        assert_eq!(add_pc.r[15],0x0800_0406,"PC is read at +4 before the branch target is halfword-aligned");

        let mut mov_pc=Gba::new();mov_pc.cpsr=0x3f;mov_pc.r[0]=0x0800_0503;mov_pc.r[15]=0x0800_0400;
        mov_pc.step_thumb(0x4687); // MOV pc,r0
        assert_eq!(mov_pc.r[15],0x0800_0502,"high-register MOV aligns its Thumb branch target");

        let mut bx=Gba::new();bx.cpsr=0x3f;bx.r[15]=0x0800_0302;
        bx.step_thumb(0x4778); // BX pc
        assert_eq!(bx.cpsr&0x20,0,"the Thumb PC operand is even and BX enters ARM state");
        assert_eq!(bx.r[15],0x0800_0304);
    }

    #[test]
    fn gamepak_undefined_entry_charges_sequential_and_internal_phases() {
        let mut thumb=Gba::new();thumb.rom_len=0x1000;thumb.cpsr=0x3f;thumb.r[15]=0x0800_00c0;
        thumb.rom[0xc0..0xc2].copy_from_slice(&0xde00u16.to_le_bytes());thumb.step();
        assert_eq!(thumb.cycles,9,"N opcode fetch, S refill, and undefined-entry internal cycle");
        let mut arm=Gba::new();arm.rom_len=0x1000;arm.cpsr=0x1f;arm.r[15]=0x0800_00c0;
        arm.rom[0xc0..0xc4].copy_from_slice(&0xee00_0010u32.to_le_bytes());arm.step();
        assert_eq!(arm.cycles,12);
    }

    #[test]
    fn arm_coprocessor_opcode_enters_undefined_mode_when_condition_passes() {
        let mut g=Gba::new();g.cpsr=0x5000_001f;g.r[13]=0x0300_7f00;g.r[15]=0x0800_0200;g.bank_sp[5]=0x0300_7f80;
        g.step_arm(0xee00_0010);
        assert_eq!(g.cpsr,0x5000_009b);
        assert_eq!(g.spsr[5],0x5000_001f);
        assert_eq!(g.r[13],0x0300_7f80);assert_eq!(g.r[14],0x0800_0204);assert_eq!(g.r[15],4);

        let mut skipped=Gba::new();skipped.cpsr=0x0000_001f;skipped.r[15]=0x0800_0200;
        skipped.step_arm(0x0e00_0010);
        assert_eq!(skipped.cpsr,0x0000_001f);assert_eq!(skipped.r[15],0x0800_0204);
    }

    #[test]
    fn gba_dummy_cp14_reads_prefetched_opcode_without_exception() {
        let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[15]=0x0800_0200;g.open_bus=0xa123_4567;
        g.step_arm(0xee10_2e10); // MRC p14,0,r2,c0,c0,0
        assert_eq!(g.r[2],0xa123_4567);assert_eq!(g.r[15],0x0800_0204);assert_eq!(g.cpsr,0x0000_001f);assert_eq!(g.cycles,2);

        g.r[15]=0x0800_0300;g.open_bus=0x5000_0000;
        g.step_arm(0xee10_fe10); // MRC p14,0,r15,c0,c0,0
        assert_eq!(g.cpsr,0x5000_001f);assert_eq!(g.r[15],0x0800_0304);assert_eq!(g.cycles,4);

        g.r[15]=0x0800_0400;
        g.step_arm(0xee00_2e10); // MCR p14,0,r2,c0,c0,0
        assert_eq!(g.r[15],0x0800_0404);assert_eq!(g.cpsr&31,0x1f);assert_eq!(g.cycles,5);
    }

    #[test]
    fn reserved_arm_opcode_enters_undefined_mode() {
        let mut g=Gba::new();g.cpsr=0x2000_001f;g.r[15]=0x0800_0300;g.bank_sp[5]=0x0300_7f80;
        g.step_arm(0xe7ff_fff0);
        assert_eq!(g.cpsr,0x2000_009b);assert_eq!(g.spsr[5],0x2000_001f);
        assert_eq!(g.r[13],0x0300_7f80);assert_eq!(g.r[14],0x0800_0304);assert_eq!(g.r[15],4);
    }

    #[test]
    fn test_class_alu_encodings_without_s_bit_are_undefined() {
        for op in [0xe100_0001,0xe120_0001,0xe140_0001,0xe160_0001,0xe300_0001] {
            let mut g=Gba::new();g.cpsr=0xa000_001f;g.r[0]=0x1234_5678;g.r[1]=0xffff_ffff;
            g.r[15]=0x0800_0380;g.bank_sp[5]=0x0300_7f80;
            g.step_arm(op);
            assert_eq!(g.r[0],0x1234_5678,"reserved test-class opcode {op:08x} must not execute as an ALU operation");
            assert_eq!(g.spsr[5],0xa000_001f);assert_eq!(g.r[14],0x0800_0384);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn arm_register_shift_rejects_pc_as_shift_register() {
        let mut g=Gba::new();g.cpsr=0x6000_001f;g.r[0]=0xdead_beef;g.r[1]=3;
        g.r[15]=0x0800_03c0;g.bank_sp[5]=0x0300_7f80;let cycles=g.cycles;
        g.step_arm(0xe1a0_0f11); // MOV r0,r1,LSL r15 (Rs is restricted to r0-r14)
        assert_eq!(g.r[0],0xdead_beef);assert_eq!(g.cycles,cycles+4);
        assert_eq!(g.spsr[5],0x6000_001f);assert_eq!(g.r[14],0x0800_03c4);assert_eq!(g.r[15],4);
    }

    #[test]
    fn arm_register_shift_reads_pc_first_operand_at_plus_twelve() {
        let mut g=Gba::new();g.r[1]=1;g.r[2]=0;g.r[15]=0x0800_0000;
        g.step_arm(0xe08f_0211); // ADD r0,pc,r1,LSL r2
        assert_eq!(g.r[0],0x0800_000d);
        assert_eq!(g.r[15],0x0800_0004);assert_eq!(g.cycles,1);
    }

    #[test]
    fn arm_psr_transfers_reject_pc_register_fields() {
        for op in [0xe10f_f000,0xe128_f00f] { // MRS pc,CPSR; MSR CPSR_f,pc
            let mut g=Gba::new();g.cpsr=0xa000_001f;g.r[15]=0x0800_03e0;g.bank_sp[5]=0x0300_7f80;
            g.step_arm(op);
            assert_eq!(g.spsr[5],0xa000_001f);assert_eq!(g.r[14],0x0800_03e4);assert_eq!(g.r[15],4);
            assert_eq!(g.cpsr,0xa000_009b);
        }
    }

    #[test]
    fn arm_multiplies_reject_pc_register_fields() {
        for op in [0xe00f_0192,0xe000_0f92,0xe000_019f,0xe020_f192,0xe08f_0293,0xe081_f293,0xe081_0f93,0xe081_029f] {
            let mut g=Gba::new();g.cpsr=0x2000_001f;g.r[0]=7;g.r[1]=11;g.r[2]=13;g.r[3]=17;
            g.r[15]=0x0800_0400;g.bank_sp[5]=0x0300_7f80;let cycles=g.cycles;
            g.step_arm(op);
            assert_eq!(g.cycles,cycles+4,"reserved multiply consumes only undefined-entry cycles");
            assert_eq!(g.spsr[5],0x2000_001f);assert_eq!(g.r[14],0x0800_0404);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn armv5_doubleword_transfer_is_undefined_on_arm7tdmi() {
        let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[0]=0x0300_0100;g.r[15]=0x0800_0500;g.bank_sp[5]=0x0300_7f80;
        g.step_arm(0xe1e0_00d4); // LDRD r0,[r0,#4]! on ARMv5TE
        assert_eq!(g.r[0],0x0300_0100,"unsupported transfer must not write back");
        assert_eq!(g.spsr[5],0x0000_001f);assert_eq!(g.r[14],0x0800_0504);assert_eq!(g.r[15],4);
    }

    #[test]
    fn reserved_arm_halfword_load_encoding_is_undefined() {
        let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[0]=0x0300_0100;g.r[1]=0xfeed_face;g.r[15]=0x0800_0580;g.bank_sp[5]=0x0300_7f80;
        g.write32(0x0300_0100,0x1234_5678);let cycles=g.cycles;
        g.step_arm(0xe1d0_1090); // reserved L=1,S=0,H=0 transfer encoding
        assert_eq!(g.r[1],0xfeed_face);assert_eq!(g.cycles,cycles+4,"reserved opcode consumes only undefined-entry cycles");
        assert_eq!(g.spsr[5],0x0000_001f);assert_eq!(g.r[14],0x0800_0584);assert_eq!(g.r[15],4);
    }

    #[test]
    fn arm_swap_rejects_program_counter_register_fields() {
        for op in [0xe10f_1092,0xe100_f092,0xe100_109f] {
            let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[0]=0x0300_0100;g.r[1]=0xfeed_face;g.r[2]=0x1122_3344;
            g.r[15]=0x0800_05a0;g.bank_sp[5]=0x0300_7f80;g.write32(0x0300_0100,0x5566_7788);let cycles=g.cycles;
            g.step_arm(op);
            assert_eq!(g.read32(0x0300_0100),0x5566_7788,"reserved SWP encoding {op:08x} must not write memory");
            assert_eq!(g.cycles,cycles+4,"reserved SWP encoding consumes only undefined-entry cycles");
            assert_eq!(g.spsr[5],0x0000_001f);assert_eq!(g.r[14],0x0800_05a4);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn register_offset_halfword_transfer_requires_zero_reserved_nibble() {
        let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[0]=0x0300_0100;g.r[1]=0xfeed_face;g.r[2]=0;
        g.r[15]=0x0800_05c0;g.bank_sp[5]=0x0300_7f80;g.write16(0x0300_0100,0x1234);let cycles=g.cycles;
        g.step_arm(0xe190_13b2); // malformed LDRH r1,[r0,r2] with bits 11-8 nonzero
        assert_eq!(g.r[1],0xfeed_face);assert_eq!(g.cycles,cycles+4,"reserved encoding consumes only undefined-entry cycles");
        assert_eq!(g.spsr[5],0x0000_001f);assert_eq!(g.r[14],0x0800_05c4);assert_eq!(g.r[15],4);

        let mut h=Gba::new();h.cpsr=0x0000_001f;h.r[0]=0x0300_0100;h.r[1]=0xfeed_face;h.r[2]=2;
        h.r[15]=0x0800_05e0;h.bank_sp[5]=0x0300_7f80;let cycles=h.cycles;
        h.step_arm(0xe0b0_10b2); // malformed post-indexed LDRH with reserved W bit
        assert_eq!(h.r[0],0x0300_0100);assert_eq!(h.r[1],0xfeed_face);assert_eq!(h.cycles,cycles+4);
        assert_eq!(h.r[14],0x0800_05e4);assert_eq!(h.r[15],4);
    }

    #[test]
    fn arm_memory_register_offsets_reject_pc() {
        for op in [0xe190_10bf,0xe790_100f] { // LDRH/LDR r1,[r0,r15]
            let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[0]=0x0300_0100;g.r[1]=0xfeed_face;
            g.r[15]=0x0800_0600;g.bank_sp[5]=0x0300_7f80;g.write32(0x0300_0100,0x1234_5678);let cycles=g.cycles;
            g.step_arm(op);
            assert_eq!(g.r[1],0xfeed_face);assert_eq!(g.cycles,cycles+4,"reserved register offset consumes only undefined-entry cycles");
            assert_eq!(g.spsr[5],0x0000_001f);assert_eq!(g.r[14],0x0800_0604);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn armv6_exclusive_transfers_are_undefined_on_arm7tdmi() {
        for op in [0xe190_1f9f,0xe180_1f92] { // LDREX r1,[r0], STREX r1,r2,[r0]
            let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[0]=0x0300_0100;g.r[1]=0xface_cafe;g.r[15]=0x0800_05c0;g.bank_sp[5]=0x0300_7f80;
            g.write32(0x0300_0100,0x1234_5678);let cycles=g.cycles;
            g.step_arm(op);
            assert_eq!(g.r[1],0xface_cafe);assert_eq!(g.read32(0x0300_0100),0x1234_5678);assert_eq!(g.cycles,cycles+4);
            assert_eq!(g.spsr[5],0x0000_001f);assert_eq!(g.r[14],0x0800_05c4);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn armv5_miscellaneous_opcodes_are_undefined_on_arm7tdmi() {
        for op in [0xe16f_1f12,0xe102_1053,0xe120_0475] { // CLZ, QADD, BKPT
            let mut g=Gba::new();g.cpsr=0x8000_001f;g.r[1]=0xdead_beef;g.r[15]=0x0800_0600;g.bank_sp[5]=0x0300_7f80;
            g.step_arm(op);
            assert_eq!(g.r[1],0xdead_beef);assert_eq!(g.spsr[5],0x8000_001f);
            assert_eq!(g.r[14],0x0800_0604);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn later_arm_multiply_and_blx_opcodes_are_undefined_on_arm7tdmi() {
        for op in [0xe101_2384,0xe041_2394,0xe12f_ff20,0xe12f_ff30] { // SMLAxy, UMAAL, BXJ r0, BLX r0
            let mut g=Gba::new();g.cpsr=0x0000_001f;g.r[1]=0x1234_5678;g.r[15]=0x0800_0700;g.bank_sp[5]=0x0300_7f80;
            g.step_arm(op);
            assert_eq!(g.r[1],0x1234_5678);assert_eq!(g.spsr[5],0x0000_001f);
            assert_eq!(g.r[14],0x0800_0704);assert_eq!(g.r[15],4);
        }

        let mut thumb=Gba::new();thumb.cpsr=0x20|0x1f;thumb.r[15]=0x0800_0800;thumb.bank_sp[5]=0x0300_7f80;
        thumb.step_thumb(0x4780); // BLX r0 on ARMv5T
        assert_eq!(thumb.spsr[5],0x3f);assert_eq!(thumb.r[14],0x0800_0802);assert_eq!(thumb.r[15],4);
    }

    #[test]
    fn thumb_armv5_blx_suffix_and_bkpt_are_undefined_on_arm7tdmi() {
        for op in [0xe800,0xbe5a] {
            let mut g=Gba::new();g.cpsr=0x4000_003f;g.r[14]=0x0800_1000;g.r[15]=0x0800_0900;g.bank_sp[5]=0x0300_7f80;
            g.step_thumb(op);
            assert_eq!(g.spsr[5],0x4000_003f);assert_eq!(g.r[13],0x0300_7f80);
            assert_eq!(g.r[14],0x0800_0902);assert_eq!(g.r[15],4);
        }
    }

    #[test]
    fn thumb_armv6_miscellaneous_encodings_are_undefined_on_arm7tdmi() {
        for op in [0xb100,0xb200,0xb660,0xb800,0xba00,0xbf00] { // CBZ, SXTH, CPS, reserved, REV, hint/IT
            let mut g=Gba::new();g.cpsr=0x2000_003f;g.r[15]=0x0800_0980;g.bank_sp[5]=0x0300_7f80;
            g.step_thumb(op);
            assert_eq!(g.spsr[5],0x2000_003f);assert_eq!(g.r[14],0x0800_0982);assert_eq!(g.r[15],4);
        }
        let mut valid=Gba::new();valid.cpsr=0x3f;valid.r[13]=0x0300_0100;valid.r[15]=0x0800_0980;
        valid.step_thumb(0xb081);
        assert_eq!(valid.r[13],0x0300_00fc);assert_eq!(valid.r[15],0x0800_0982);
    }

    #[test]
    fn eeprom_status_occupies_only_gamepak_data_bit_zero() {
        let mut g=Gba::new();g.save_kind=2;g.rom_len=0x1000;g.eeprom_busy=10;
        assert_eq!(g.read16(0x0d00_0000),0);
        g.cycles=10;
        assert_eq!(g.read16(0x0d00_0000),1);
        assert_eq!(g.read32(0x0d00_0000),0x0001_0001);
    }

    #[test]
    fn arm_and_thumb_swi_extract_their_respective_comment_bytes() {
        let mut arm=Gba::new();arm.r[15]=0x0300_0000;arm.r[13]=0x0300_7f00;arm.cpsr=0x1f;arm.bank_sp[3]=0x0300_7fe0;
        arm.write32(0x0300_0000,0xef0d_0000); // ARM BIOS convention: SWI 0Dh << 16
        arm.step();
        assert_eq!((arm.r[15],arm.r[14],arm.cpsr&0xff),(8,0x0300_0004,0x93));
        while arm.r[15]<0x4000{arm.step()}
        assert_eq!(arm.r[0],0xbaae_187f);assert_eq!(arm.r[15],0x0300_0004);

        let mut thumb=Gba::new();thumb.r[15]=0x0300_0000;thumb.r[13]=0x0300_7f00;thumb.cpsr=0x3f;thumb.bank_sp[3]=0x0300_7fe0;
        thumb.write16(0x0300_0000,0xdf0d);
        thumb.step();
        assert_eq!((thumb.r[15],thumb.r[14],thumb.cpsr&0xff),(8,0x0300_0002,0x93));
        while thumb.r[15]<0x4000{thumb.step()}
        assert_eq!(thumb.r[0],0xbaae_187f);assert_eq!(thumb.r[15],0x0300_0002);
    }

    #[test]
    fn gamepak_swi_entry_charges_the_second_sequential_pipeline_phase() {
        let mut thumb=Gba::new();thumb.rom_len=0x1000;thumb.cpsr=0x3f;thumb.r[15]=0x0800_00c0;
        thumb.rom[0xc0..0xc2].copy_from_slice(&0xdf00u16.to_le_bytes());thumb.step();
        assert_eq!(thumb.cycles,8,"five-cycle opcode fetch plus three-cycle sequential refill");
        let mut arm=Gba::new();arm.rom_len=0x1000;arm.cpsr=0x1f;arm.r[15]=0x0800_00c0;
        arm.rom[0xc0..0xc4].copy_from_slice(&0xef00_0000u32.to_le_bytes());arm.step();
        assert_eq!(arm.cycles,11,"N+S opcode fetch plus the outstanding S pipeline half");
    }

    #[test]
    fn architectural_swi_executes_bios_arithmetic_routines() {
        fn call(n:u8,args:[u32;3])->Gba {
            let mut g=Gba::new();g.r[..3].copy_from_slice(&args);g.r[13]=0x0300_7f00;
            g.r[15]=0x0300_0000;g.cpsr=0x1f;g.bank_sp[3]=0x0300_7fe0;
            g.write32(0x0300_0000,0xef00_0000|((n as u32)<<16));g.step();
            while g.r[15]<0x4000{g.step()}
            assert_eq!(g.r[15],0x0300_0004);
            g
        }
        let div=call(6,[(-7i32)as u32,3,0]);
        assert_eq!((div.r[0],div.r[1],div.r[3]),((-2i32)as u32,(-1i32)as u32,2));
        let sqrt=call(8,[0x1234_5678,0,0]);
        // This is the bundled stub's result; its implementation deliberately
        // remains observable instead of being replaced by the HLE routine.
        assert_eq!(sqrt.r[0],0x4fff);
    }

    #[test]
    fn architectural_swi_executes_bios_copy_routines() {
        fn run(g:&mut Gba,n:u8) {
            g.r[13]=0x0300_7f00;g.r[15]=0x0300_0000;g.cpsr=0x1f;
            g.bank_sp[3]=0x0300_7fe0;g.write32(0x0300_0000,0xef00_0000|((n as u32)<<16));g.step();
            while g.r[15]<0x4000{g.step()}
            assert_eq!(g.r[15],0x0300_0004);
        }
        let mut set=Gba::new();
        for(i,v)in[0x1234,0xabcd,0x5678].into_iter().enumerate(){set.write16(0x0200_0100+i as u32*2,v)}
        set.r[0]=0x0200_0100;set.r[1]=0x0300_0100;set.r[2]=3;run(&mut set,0x0b);
        assert_eq!((set.read16(0x0300_0100),set.read16(0x0300_0102),set.read16(0x0300_0104)),(0x1234,0xabcd,0x5678));

        let mut fast=Gba::new();
        for i in 0..8{fast.write32(0x0200_0200+i*4,0x1020_3040+i)}
        fast.r[0]=0x0200_0200;fast.r[1]=0x0300_0200;fast.r[2]=8;run(&mut fast,0x0c);
        for i in 0..8{assert_eq!(fast.read32(0x0300_0200+i*4),0x1020_3040+i)}
    }

    #[test]
    fn high_swi_numbers_still_traverse_the_installed_bios() {
        let mut g=Gba::new();g.r[0]=0x1234_5678;g.r[13]=0x0300_7f00;
        g.r[15]=0x0300_0000;g.cpsr=0x1f;g.bank_sp[3]=0x0300_7fe0;
        g.write32(0x0300_0000,0xef26_0000);g.step();
        assert_eq!(g.r[15],8,"the instruction must enter the BIOS rather than invoke HLE HardReset");
        while g.r[15]<0x4000{g.step()}
        assert_eq!((g.r[0],g.r[15]),(0x1234_5678,0x0300_0004));
    }

    #[test]
    fn architectural_swi_executes_bios_lz77_wram_decompression() {
        let mut g=Gba::new();
        // Six literals followed by a six-byte backreference: "ABCABCABCABC".
        for(i,b)in [0x10,12,0,0,0x02,b'A',b'B',b'C',b'A',b'B',b'C',0x30,0x05].into_iter().enumerate(){
            g.write8(0x0200_0100+i as u32,b);
        }
        g.r[0]=0x0200_0100;g.r[1]=0x0300_0100;g.r[13]=0x0300_7f00;
        g.r[15]=0x0300_0000;g.cpsr=0x1f;g.bank_sp[3]=0x0300_7fe0;
        g.write32(0x0300_0000,0xef11_0000);g.step();
        while g.r[15]<0x4000{g.step()}
        assert_eq!(&g.iwram[0x100..0x10c],b"ABCABCABCABC");
        assert_eq!(g.r[15],0x0300_0004);
    }

    #[test]
    fn eeprom_dma_validates_command_and_stop_bits() {
        fn put(g:&mut Gba,bits:&[u8]){for(i,&b)in bits.iter().enumerate(){g.write16(0x0200_0000+i as u32*2,b as u16)}}
        let mut g=Gba::new();g.save_kind=2;g.rom_len=0x1000;
        let mut read=vec![1,1,0,0,0,1,0,1,0];
        put(&mut g,&read);assert!(g.eeprom_dma(0x0200_0000,0x0d00_0000,9));
        assert_eq!(g.eeprom_addr,5*8);
        read[0]=0;put(&mut g,&read);g.eeprom_addr=0;
        assert!(g.eeprom_dma(0x0200_0000,0x0d00_0000,9));
        assert_eq!(g.eeprom_addr,0,"invalid read opcode is ignored");
        let mut write=vec![1,0,0,0,0,1,0,1];
        for _ in 0..8{for bit in(0..8).rev(){write.push((0xa5>>bit)&1)}}write.push(1);
        put(&mut g,&write);assert!(g.eeprom_dma(0x0200_0000,0x0d00_0000,73));
        assert_eq!(&g.sram[40..48],&[0xff;8],"invalid stop bit is ignored");
        *write.last_mut().unwrap()=0;put(&mut g,&write);
        assert!(g.eeprom_dma(0x0200_0000,0x0d00_0000,73));
        assert_eq!(&g.sram[40..48],&[0xa5;8]);
        let long_read=[vec![1,1],vec![0;15]].concat();put(&mut g,&long_read);
        g.eeprom_addr=40;assert!(g.eeprom_dma(0x0200_0000,0x0d00_0000,17));
        assert_eq!(g.eeprom_addr,40,"14-bit frames are rejected after 6-bit geometry is latched");
        let mut h=Gba::new();h.save_kind=2;let mut invalid=long_read.clone();invalid[0]=0;put(&mut h,&invalid);
        h.eeprom_dma(0x0200_0000,0x0d00_0000,17);assert_eq!(h.eeprom_bits,0);
        g.sram[0]=0x42;g.reset();
        assert_eq!(g.eeprom_bits,6,"cartridge geometry survives console reset");
        assert_eq!(g.sram[0],0x42,"console reset preserves cartridge save data");
    }

    #[test]
    fn large_eeprom_ignores_four_unused_upper_address_bits() {
        fn put(g:&mut Gba,bits:&[u8]){for(i,&b)in bits.iter().enumerate(){g.write16(0x0200_0000+i as u32*2,b as u16)}}
        let mut g=Gba::new();g.save_kind=2;g.rom_len=0x0200_0000;
        let block=0x155usize;
        let mut read=vec![1,1];
        let transmitted=0x3c00|block;
        for bit in (0..14).rev(){read.push(((transmitted>>bit)&1)as u8)}
        read.push(0);put(&mut g,&read);
        assert!(g.eeprom_dma(0x0200_0000,0x0dff_ff00,17));
        assert_eq!(g.eeprom_bits,14);assert_eq!(g.eeprom_addr,block*8);
    }

    #[test]
    fn repeating_timed_eeprom_dma_keeps_enable_and_internal_pointers() {
        let mut g=Gba::new();g.save_kind=2;g.rom_len=0x1000;
        for (i,&bit) in [1u16,1,0,0,0,0,0,0,0].iter().enumerate(){g.write16(0x0200_0000+i as u32*2,bit)}
        g.write32(0x0400_00d4,0x0200_0000);g.write32(0x0400_00d8,0x0d00_0000);
        g.write16(0x0400_00dc,9);g.write16(0x0400_00de,0x9200);
        g.run_dma(3,1);
        assert_ne!(g.io[0xdf]&0x80,0);
        assert_eq!(g.dma_src_cur[3],0x0200_0012);
        assert_eq!(g.dma_dst_cur[3],0x0d00_0012);
        g.run_dma(3,1);
        assert_eq!(g.dma_src_cur[3],0x0200_0024);
        assert_eq!(g.dma_dst_cur[3],0x0d00_0024);
    }

    #[test]
    fn eeprom_programming_busy_period_starts_after_dma_completion() {
        let mut g=Gba::new();g.save_kind=2;g.rom_len=0x1000;
        let mut bits=vec![1u16,0,0,0,0,0,0,0];
        bits.extend([0u16;64]);bits.push(0);
        for (i,&bit) in bits.iter().enumerate(){g.write16(0x0200_0000+i as u32*2,bit)}
        g.write32(0x0400_00d4,0x0200_0000);g.write32(0x0400_00d8,0x0d00_0000);
        g.write16(0x0400_00dc,73);g.write16(0x0400_00de,0x8000);
        assert_eq!(g.eeprom_busy,g.cycles+108_368);
        assert_eq!(g.read16(0x0d00_0000)&1,0);
        let deadline=g.eeprom_busy;let mut retry=vec![1u16,0,0,0,0,0,0,0];retry.extend([1u16;64]);retry.push(0);
        for(i,&bit)in retry.iter().enumerate(){g.write16(0x0200_0400+i as u32*2,bit)}
        assert!(g.eeprom_dma(0x0200_0400,0x0d00_0000,73));
        assert_eq!(&g.sram[..8],&[0;8],"a command sent while programming is ignored");
        assert_eq!(g.eeprom_busy,deadline,"rejected commands do not restart the busy interval");
        g.sram[..8].fill(0xff);g.eeprom_addr=0;
        assert!(g.eeprom_dma(0x0d00_0000,0x0200_0200,68));
        assert!((0..68).all(|i|g.read16(0x0200_0200+i*2)==0),"busy EEPROM drives every serial data bit low");
        g.cycles=g.eeprom_busy;
        assert_eq!(g.read16(0x0d00_0000)&1,1);
        assert!(g.eeprom_dma(0x0d00_0000,0x0200_0300,68));
        assert!((0..4).all(|i|g.read16(0x0200_0300+i*2)==0));
        assert!((4..68).all(|i|g.read16(0x0200_0300+i*2)==1));
    }

    #[test]
    fn console_reset_preserves_remaining_eeprom_programming_time() {
        let mut g=Gba::new();g.save_kind=2;g.rom_len=0x1000;
        g.cycles=12_000;g.eeprom_busy=20_000;
        g.reset();
        assert_eq!(g.cycles,0);assert_eq!(g.eeprom_busy,8_000);
        assert_eq!(g.read16(0x0d00_0000)&1,0);
        g.cycles=8_000;assert_eq!(g.read16(0x0d00_0000)&1,1);
        g.cycles=9_000;g.eeprom_busy=8_000;g.reset();
        assert_eq!(g.eeprom_busy,0,"a completed write does not become busy again");
    }

    #[test]
    fn save_detection_requires_documented_flash_signature() {
        assert_eq!(Gba::detect_save(b"SRAM_V113 ... FLASH write failed"),(false,3));
        assert_eq!(Gba::detect_save(b"SRAM_F_V110"),(false,3));
        assert_eq!(Gba::detect_save(b"FLASH_V126"),(false,1));
        assert_eq!(Gba::detect_save(b"FLASH512_V130"),(false,1));
        assert_eq!(Gba::detect_save(b"FLASH1M_V103"),(true,1));
        assert_eq!(Gba::detect_save(b"xFLASH1M_V103"),(false,0),"unaligned text is not a cartridge ID");
        assert_eq!(Gba::detect_save(b"xxxxEEPROM_V124"),(false,2));
    }

    #[test]
    fn cartridge_without_backup_hardware_has_no_writable_sram() {
        let mut g=Gba::new();g.save_kind=0;g.sram[0x1234]=0;
        assert_eq!(g.read8(0x0e00_1234),0xff);
        g.write8(0x0e00_1234,0x5a);
        assert_eq!(g.read8(0x0e00_1234),0xff);
    }

    #[test]
    fn boktai_game_code_enables_both_cartridge_clock_and_solar_sensor() {
        let mut rom=[0u8;0x100];rom[0xac]=b'U';
        assert_eq!(Gba::detect_peripherals(&rom),(true,true,false,false,false));
        rom[0xc4]=1;
        assert_eq!(Gba::detect_peripherals(&rom),(false,false,false,false,false),"a game-code prefix alone must not replace ordinary ROM with GPIO");
        rom[0xc4]=0;
        rom[0xac]=b'A';rom[0x20..0x28].copy_from_slice(b"SIIRTC_V");
        assert_eq!(Gba::detect_peripherals(&rom),(true,false,false,false,false));
    }

    #[test]
    fn rom_loader_rejects_images_without_a_complete_gba_header() {
        assert_eq!(emu_load_rom(-1),0);
        assert_eq!(emu_load_rom(0),0);
        assert_eq!(emu_load_rom(0xbf),0);
        assert_eq!(emu_load_rom((ROM_CAP+1)as i32),0);
    }

    #[test]
    fn flash_can_program_f0_data_without_confusing_reset_command() {
        let mut g=Gba::new();g.save_kind=1;
        g.write8(0x0e00_5555,0xaa);g.write8(0x0e00_2aaa,0x55);
        g.write8(0x0e00_5555,0xa0);g.write8(0x0e00_1234,0xf0);
        assert_eq!(g.sram[0x1234],0xf0);
        g.flash_id=true;g.write8(0x0e00_1234,0xf0);
        assert!(g.flash_id,"reset command is address-decoded");
        g.write8(0x0e00_5555,0xf0);
        assert!(g.flash_id,"direct timeout reset is not supported by Panasonic flash");
        g.write8(0x0e00_5555,0xaa);g.write8(0x0e00_2aaa,0x55);g.write8(0x0e00_5555,0xf0);
        assert!(!g.flash_id,"the documented unlock sequence exits ID mode");
        g.flash_1m=true;g.flash_id=true;g.write8(0x0e00_5555,0xf0);
        assert!(!g.flash_id,"Macronix flash accepts the direct timeout reset command");
    }

    #[test]
    fn flash_sector_erase_requires_sector_base_address() {
        let mut g=Gba::new();g.save_kind=1;g.sram[0x3000..0x4000].fill(0);
        let erase_prefix=|g:&mut Gba|{g.write8(0x0e00_5555,0xaa);g.write8(0x0e00_2aaa,0x55);g.write8(0x0e00_5555,0x80);g.write8(0x0e00_5555,0xaa);g.write8(0x0e00_2aaa,0x55)};
        erase_prefix(&mut g);g.write8(0x0e00_3123,0x30);
        assert!(g.sram[0x3000..0x4000].iter().all(|&v|v==0),"non-base address must not erase its containing sector");
        erase_prefix(&mut g);g.write8(0x0e00_3000,0x30);
        assert!(g.sram[0x3000..0x4000].iter().all(|&v|v==0xff));
    }

    #[test]
    fn flash_chip_erase_respects_detected_device_capacity() {
        let erase=|g:&mut Gba|{g.write8(0x0e00_5555,0xaa);g.write8(0x0e00_2aaa,0x55);g.write8(0x0e00_5555,0x80);g.write8(0x0e00_5555,0xaa);g.write8(0x0e00_2aaa,0x55);g.write8(0x0e00_5555,0x10)};
        let mut g=Gba::new();g.save_kind=1;g.sram.fill(0);
        erase(&mut g);
        assert!(g.sram[..0x10000].iter().all(|&v|v==0xff));
        assert!(g.sram[0x10000..].iter().all(|&v|v==0),"a 64K chip cannot erase nonexistent bank storage");
        g.flash_1m=true;erase(&mut g);
        assert!(g.sram.iter().all(|&v|v==0xff),"a 128K chip erase covers both switchable banks");
    }

    #[test]
    fn wide_save_bus_stores_rotate_source_to_addressed_byte_lane() {
        let mut g=Gba::new();g.save_kind=3;
        g.write16(0x0e00_0001,0x1234);
        assert_eq!(g.sram[1],0x12);
        g.write32(0x0e00_0006,0x1122_3344);
        assert_eq!(g.sram[6],0x22);
        assert_eq!(g.read16(0x0e00_0001),0x1212);
        assert_eq!(g.read32(0x0e00_0006),0x2222_2222);
    }

    #[test]
    fn parallel_save_reads_require_code_on_internal_bus() {
        let mut g=Gba::new();g.save_kind=1;g.sram[0x1234]=0x5a;
        g.r[15]=0x0300_0000;
        assert_eq!(g.read8(0x0e00_1234),0x5a);
        g.open_bus=0x4433_2211;g.r[15]=0x0800_0000;
        assert_eq!(g.read8(0x0e00_1234),0x11);
        g.save_kind=3;
        assert_eq!(g.read8(0x0e00_1234),0x11);
        g.r[15]=0x0200_0000;
        assert_eq!(g.read8(0x0e00_1234),0x5a);
    }

    #[test]
    fn memory_control_can_disable_wram() {
        let mut g=Gba::new();
        g.write32(0x0200_0000,0x1122_3344);
        g.write32(0x0300_0000,0x5566_7788);
        g.open_bus=0xa1b2_c3d4;
        g.memctl|=1;
        assert_eq!(g.read32(0x0200_0000),0xa1b2_c3d4);
        assert_eq!(g.read32(0x0300_0000),0xa1b2_c3d4);
        g.write32(0x0200_0000,0xffff_ffff);
        g.write32(0x0300_0000,0xffff_ffff);
        g.memctl&=!1;
        assert_eq!(g.read32(0x0200_0000),0x1122_3344);
        assert_eq!(g.read32(0x0300_0000),0x5566_7788);
    }

    #[test]
    fn word_bus_cycles_distinguish_io_oam_from_video_ram() {
        let mut g=Gba::new();
        g.io[0]=0x80;
        assert_eq!(g.data_cycles(0x0400_0000,true),1);
        assert_eq!(g.data_cycles(0x0700_0000,true),1);
        assert_eq!(g.data_cycles(0x0500_0000,true),2);
        assert_eq!(g.data_cycles(0x0600_0000,true),2);
    }

    #[test]
    fn active_display_contends_for_video_buses() {
        let mut g=Gba::new();
        assert_eq!(g.data_cycles(0x0500_0000,true),3);
        assert_eq!(g.data_cycles(0x0600_0000,false),2);
        assert_eq!(g.data_cycles(0x0700_0000,true),2);

        g.cycles=960;
        assert_eq!(g.data_cycles(0x0500_0000,true),2,"HBlank");
        assert_eq!(g.data_cycles(0x0700_0000,true),1,"HBlank OAM");
        g.cycles=0;
        g.scanline_override=160;
        assert_eq!(g.data_cycles(0x0600_0000,true),2,"VBlank");
        g.scanline_override=0xff;
        g.io[0]=0x80;
        assert_eq!(g.data_cycles(0x0600_0000,true),2,"forced blank");
    }

    #[test]
    fn ewram_wait_control_counts_waitstates_plus_the_bus_access() {
        let mut g=Gba::new();
        assert_eq!(g.data_cycles(0x0200_0000,false),3);
        assert_eq!(g.data_cycles(0x0200_0000,true),6);
        g.memctl=(g.memctl&!0x0f00_0000)|0x0e00_0000;
        assert_eq!(g.data_cycles(0x0200_0000,false),2);
        assert_eq!(g.data_cycles(0x0200_0000,true),4);
        g.memctl&=!0x20;
        assert_eq!(g.data_cycles(0x0200_0000,true),1,"disabled EWRAM maps to single-cycle IWRAM");
    }

    #[test]
    fn arm_fetch_from_video_buses_uses_two_halfword_cycles() {
        for base in [0x0500_0000,0x0600_0000] {
            let mut arm=Gba::new();arm.io[0]=0x80;arm.write32(base,0xe1a0_0000);arm.r[15]=base;
            arm.step();assert_eq!(arm.cycles,2);
            let mut thumb=Gba::new();thumb.io[0]=0x80;thumb.write16(base,0x46c0);thumb.r[15]=base;thumb.cpsr|=0x20;
            thumb.step();assert_eq!(thumb.cycles,1);
        }
    }

    #[test]
    fn active_display_contends_with_instruction_fetches_from_video_buses() {
        for base in [0x0500_0000,0x0600_0000] {
            let mut arm=Gba::new();arm.write32(base,0xe1a0_0000);arm.r[15]=base;
            arm.step();assert_eq!(arm.cycles,3);
            let mut thumb=Gba::new();thumb.write16(base,0x46c0);thumb.r[15]=base;thumb.cpsr|=0x20;
            thumb.step();assert_eq!(thumb.cycles,2);
        }
        let mut oam=Gba::new();oam.write32(0x0700_0000,0xe1a0_0000);oam.r[15]=0x0700_0000;
        oam.step();assert_eq!(oam.cycles,2);
    }

    #[test]
    fn instruction_fetch_from_save_bus_honors_sram_wait_control() {
        for (wait,cycles) in [(0u16,4u64),(1,3),(2,2),(3,8)] {
            let mut g=Gba::new();g.save_kind=3;g.r[15]=0x0e00_0000;
            g.write16(0x0400_0204,wait);g.step();
            assert_eq!(g.cycles,cycles);
        }
    }

    #[test]
    fn arm_load_to_pc_charges_target_pipeline_refill() {
        let run=|target:u32| {
            let mut g=Gba::new();g.r[15]=0x0300_0100;g.r[0]=0x0300_0000;
            g.write32(0x0300_0000,target);g.step_arm(0xe590_f000); // LDR pc,[r0]
            assert_eq!(g.r[15],target&!3);g.cycles
        };
        assert_eq!(run(0x0300_0200),3,"internal target has a one-cycle sequential refill phase");
        assert_eq!(run(0x0800_0200),5,"GamePak target obeys its sequential WAITCNT phase");
    }

    #[test]
    fn arm_alu_and_block_loads_to_pc_charge_target_refill() {
        let mov=|target:u32|{let mut g=Gba::new();g.r[15]=0x0300_0100;g.r[0]=target;g.step_arm(0xe1a0_f000);g.cycles};
        assert_eq!(mov(0x0300_0200),1);assert_eq!(mov(0x0800_0200),3);
        let ldm=|target:u32|{let mut g=Gba::new();g.r[15]=0x0300_0100;g.r[0]=0x0300_0000;g.write32(g.r[0],target);g.step_arm(0xe890_8000);g.cycles};
        assert_eq!(ldm(0x0300_0200),3);assert_eq!(ldm(0x0800_0200),5);
    }

    #[test]
    fn arm_exception_return_aligns_thumb_target_before_refill() {
        let mut g=Gba::new();g.cpsr=0x13;g.spsr[3]=0x3f;g.r[15]=0x0300_0100;g.r[0]=0x0801_ffff;
        g.step_arm(0xe1b0_f000); // MOVS pc,r0
        assert_eq!(g.r[15],0x0801_fffe);assert_ne!(g.cpsr&0x20,0);
        assert_eq!(g.cycles,5,"the aligned Thumb refill crosses the 128 KiB GamePak boundary");
    }

    #[test]
    fn memory_and_internal_ops_break_disabled_gamepak_sequential_fetches() {
        assert!(Gba::breaks_cart_prefetch(0x6801,true));
        assert!(Gba::breaks_cart_prefetch(0x4341,true));
        assert!(Gba::breaks_cart_prefetch(0x6001,true));
        assert!(Gba::breaks_cart_prefetch(0xe590_1000,false));
        assert!(Gba::breaks_cart_prefetch(0xe000_0190,false));
        assert!(Gba::breaks_cart_prefetch(0xe580_1000,false));

        let next_fetch=|prefetch:bool|{
            let mut g=Gba::new();g.rom_len=0x1000;g.cpsr=0x3f;g.r[15]=0x0800_00c0;g.r[0]=0x0300_0000;
            g.rom[0xc0..0xc4].copy_from_slice(&[0x01,0x68,0xc0,0x46]);
            g.last_fetch_pc=0x0800_00be;g.last_fetch_thumb=true;
            if prefetch{g.write16(0x0400_0204,0x4000)}
            g.step();let before=g.cycles;g.step();g.cycles-before
        };
        assert_eq!(next_fetch(false),5,"disabled prefetch turns the post-load fetch non-sequential");
        assert_eq!(next_fetch(true),3,"enabled prefetch keeps the following opcode sequential");

        let mut store=Gba::new();store.rom_len=0x1000;store.cpsr=0x3f;store.r[15]=0x0800_00c0;store.r[0]=0x0300_0000;
        store.rom[0xc0..0xc4].copy_from_slice(&[0x01,0x60,0xc0,0x46]); // STR r1,[r0]; NOP
        store.last_fetch_pc=0x0800_00be;store.last_fetch_thumb=true;
        store.step();let before=store.cycles;store.step();
        assert_eq!(store.cycles-before,5,"a store makes the next disabled-prefetch ROM fetch non-sequential");
    }

    #[test]
    fn disabled_prefetch_makes_the_load_opcode_itself_nonsequential() {
        let run=|op:u16,prefetch:bool| {
            let mut g=Gba::new();g.rom_len=0x1000;g.cpsr=0x3f;g.r[15]=0x0800_00c0;g.r[0]=0x0300_0000;
            g.rom[0xc0..0xc2].copy_from_slice(&op.to_le_bytes());
            g.last_fetch_pc=0x0800_00be;g.last_fetch_thumb=true;
            if prefetch{g.write16(0x0400_0204,0x4000)}
            g.step();g.cycles
        };
        assert_eq!(run(0x6801,false),7,"LDR fetch changes from S to N before its data and internal cycles");
        assert_eq!(run(0x6801,true),5);
        assert_eq!(run(0x6001,false),4,"STR is not one of the internal-cycle prefetch-disable bug opcodes");
    }

    #[test]
    fn broken_arm_rom_stream_precharges_load_wait_penalty() {
        let mut g=Gba::new();g.rom_len=0x1000;g.cpsr=0x1f;g.r[15]=0x0800_00c0;
        g.r[0]=0x0300_0100;g.r[3]=0x0400_0100;
        g.rom[0xc0..0xc4].copy_from_slice(&0xe1c0_10b0u32.to_le_bytes()); // STRH r1,[r0]
        g.rom[0xc4..0xc8].copy_from_slice(&0xe1d3_20b0u32.to_le_bytes()); // LDRH r2,[r3]
        g.last_fetch_pc=0x0800_00bc;g.last_fetch_thumb=false;
        g.io[0x102]=0x80;g.timer_start[0]=0;
        g.step();g.step();
        assert_eq!(g.r[2],11,"the N-S penalty elapses before the MMIO load becomes visible");
        assert_eq!(g.cycles,17,"precharging changes ordering, not aggregate instruction cost");
    }

    #[test]
    fn consecutive_thumb_memory_ops_reuse_broken_rom_stream() {
        let mut g=Gba::new();g.rom_len=0x1000;g.cpsr=0x3f;g.r[15]=0x0800_00c0;
        g.r[0]=0x0300_0100;g.r[3]=0x0400_0100;
        g.rom[0xc0..0xc2].copy_from_slice(&0x8001u16.to_le_bytes()); // STRH r1,[r0]
        g.rom[0xc2..0xc4].copy_from_slice(&0x881au16.to_le_bytes()); // LDRH r2,[r3]
        g.last_fetch_pc=0x0800_00be;g.last_fetch_thumb=true;
        g.io[0x102]=0x80;g.timer_start[0]=0;
        g.step();g.step();
        assert_eq!(g.r[2],6,"Thumb exposes the load before its shortened trailing fetch");
        assert_eq!(g.cycles,9);
    }

    #[test]
    fn msr_psr_writes_flags_and_control_but_preserves_reserved_bytes() {
        let mut g=Gba::new();
        g.cpsr=0x13;
        g.spsr[3]=0x0012_3400;
        g.r[0]=0xa5c3_5a92;
        g.r[15]=0x0300_0000;
        g.step_arm(0xe16f_f000); // MSR SPSR_fsxc, r0
        assert_eq!(g.spsr[3],0xa512_3492);

        g.r[15]=0x0300_0004;
        g.step_arm(0xe14f_1000); // MRS r1, SPSR
        assert_eq!(g.r[1],0xa512_3492);

        g.r[0]=0x33;
        g.r[15]=0x0300_0008;
        g.step_arm(0xe121_f000); // MSR CPSR_c, r0
        assert_eq!(g.cpsr&0x3f,0x13,"MSR cannot directly change the T bit");
    }

    #[test]
    fn timer_overflow_is_visible_at_instruction_boundary() {
        let mut g=Gba::new();
        g.r[15]=0x0300_0000;
        g.write32(0x0300_0000,0xe1a0_0000);
        g.write32(0x0300_0004,0xe1a0_0000);
        g.write16(0x0400_0100,0xffff);
        g.write16(0x0400_0102,0x00c0);
        for _ in 0..4{g.step();assert_eq!(g.read16(0x0400_0202)&8,0)}
        g.step();
        assert_ne!(g.read16(0x0400_0202)&8,0);
        assert_eq!(g.timer_value(0),0xffff);
    }

    #[test]
    fn timer_start_has_three_cycle_synchronization_latency() {
        let mut g=Gba::new();g.cycles=100;
        g.write16(0x0400_0100,0);g.write8(0x0400_0102,0x80);
        assert_eq!(g.timer_start[0],103);
        assert_eq!(g.timer_value(0),0,"reads before the start edge retain the reload value");
        g.cycles=103;assert_eq!(g.timer_value(0),0);
        g.cycles=107;assert_eq!(g.timer_value(0),4);
    }

    #[test]
    fn timer_zero_does_not_echo_unsupported_count_up_bit() {
        let mut g=Gba::new();
        g.write8(0x0400_0102,0xff);g.write8(0x0400_0106,0xff);
        assert_eq!(g.read8(0x0400_0102),0xc3);
        assert_eq!(g.read8(0x0400_0106),0xc7);
    }

    #[test]
    fn live_timer_prescaler_change_preserves_current_count() {
        let mut g=Gba::new();
        g.write16(0x0400_0100,0);g.write8(0x0400_0102,0x80);
        g.cycles=13;
        assert_eq!(g.timer_value(0),10);
        g.write8(0x0400_0102,0x81);
        assert_eq!(g.timer_value(0),12);
        g.cycles=79;
        assert_eq!(g.timer_value(0),13);
    }

    #[test]
    fn live_timer_countup_change_uses_parent_overflow_epoch() {
        let mut g=Gba::new();
        g.write16(0x0400_0100,0xfffe);g.write8(0x0400_0102,0xc0);
        g.write16(0x0400_0104,0);g.write8(0x0400_0106,0x80);
        g.cycles=13;
        assert_eq!(g.timer_overflows(0),5);assert_eq!(g.timer_value(1),10);
        g.write8(0x0400_0106,0x84);
        assert_eq!(g.timer_value(1),12);
        g.cycles=15;
        assert_eq!(g.timer_value(1),12);
        g.cycles=17;
        assert_eq!(g.timer_value(1),12,"a same-cycle parent overflow has not propagated yet");
        g.cycles=18;
        assert_eq!(g.timer_value(1),13);
    }

    #[test]
    fn timer_write_materializes_a_pending_reload() {
        let mut g=Gba::new();
        g.write16(0x0400_0100,0xffff);
        g.write8(0x0400_0102,0x80);
        g.write16(0x0400_0100,0xfffc);
        g.cycles=4;
        g.write8(0x0400_0102,0x81);
        assert_eq!(g.timer_base[0],0xfffe);
        assert_eq!(g.timer_value(0),0xfffe,"the old clock remains active during the two-cycle handoff");
        assert_eq!(g.timer_total[0],1);
    }

    #[test]
    fn timer_reclock_handoff_applies_reload_crossed_during_delay() {
        let mut g=Gba::new();
        g.write16(0x0400_0100,0xfffe);g.write8(0x0400_0102,0xc0);
        g.write16(0x0400_0100,0xfff0);g.cycles=3;
        g.write8(0x0400_0102,0xc1);
        assert_eq!(g.timer_base[0],0xfff0);
        assert_eq!(g.timer_value(0),0xfff0);
        assert_eq!(g.timer_total[0],1);
        assert_eq!(g.read16(0x0400_0202)&8,8,"an overflow during the real handoff still requests IRQ");
    }

    #[test]
    fn timer_word_write_uses_new_reload_only_on_start_edge() {
        let mut g=Gba::new();g.cycles=100;
        g.write32(0x0400_0100,0x0080_ff00);
        assert_eq!(g.timer_value(0),0xff00,"a simultaneous reload/control write starts from the new reload");
        g.cycles+=11;
        assert_eq!(g.timer_value(0),0xff08);
        g.write32(0x0400_0100,0x0080_f000);
        assert_eq!(g.timer_value(0),0xff08,"an already-running timer is not restarted by another word write");
        assert_eq!(g.timer_reload[0],0xf000,"the replacement reload is retained for the next overflow");
    }

    #[test]
    fn waitcnt_masks_unused_and_read_only_bits() {
        let mut g=Gba::new();
        g.write16(0x0400_0204,0xffff);
        assert_eq!(g.read16(0x0400_0204),0x5fff);
    }

    #[test]
    fn gamepak_sequential_access_restarts_at_128k_boundary() {
        let g=Gba::new();
        assert_eq!(g.cart_fetch_cycles(0x0801_fffe,true,true),3);
        assert_eq!(g.cart_fetch_cycles(0x0802_0000,true,true),5);
        assert_eq!(g.cart_fetch_cycles(0x0802_0002,true,true),3);
        assert_eq!(g.data_cycles_seq(0x0802_0001,false,true),5,"odd halfword/byte bus access aligns onto the boundary");
        assert_eq!(g.data_cycles_seq(0x0802_0001,true,true),8,"unaligned word starts with a mandatory nonsequential halfword");
        assert_eq!(g.data_cycles(0x0e00_0000,false),5,"SRAM wait control encodes waits plus one access cycle");
    }

    #[test]
    fn dma_fixed_and_decrementing_gamepak_sources_remain_nonsequential() {
        let run=|source_mode:u16|{
            let mut g=Gba::new();
            g.write32(0x0400_00bc,0x0800_0004);
            g.write32(0x0400_00c0,0x0300_0000);
            g.write16(0x0400_00c4,2);
            g.write16(0x0400_00c6,0x8000|(source_mode<<7));
            g.cycles
        };
        assert_eq!(run(0),12,"incrementing ROM addresses use N then S waitstates");
        assert_eq!(run(1),14,"decrementing ROM addresses are separate nonsequential accesses");
        assert_eq!(run(2),14,"a fixed ROM address is nonsequential on every access");
    }

    #[test]
    fn cascaded_timer_keeps_overflows_across_reload_and_restart() {
        let mut g=Gba::new();
        g.write16(0x0400_0100,0xfffe);
        g.write16(0x0400_0104,0xfffe);
        g.write16(0x0400_0102,0x0080);
        g.write16(0x0400_0106,0x0084);
        g.cycles=5;g.update_timers();
        assert_eq!(g.timer_overflows(0),1);
        assert_eq!(g.timer_value(1),0xffff);

        g.write16(0x0400_0100,0xffff);
        g.cycles=7;g.update_timers();
        assert_eq!(g.timer_overflows(0),2);
        assert_eq!(g.timer_overflows(1),1);

        g.write16(0x0400_0102,0);
        assert_eq!(g.timer_overflows(0),4,"the old clock runs through the stop handoff");
        g.cycles=9;
        g.write16(0x0400_0102,0x0080);
        g.cycles+=5;g.update_timers();
        assert_eq!(g.timer_overflows(0),6);
        assert_eq!(g.timer_overflows(1),3);
    }

    #[test]
    fn write_only_dma_registers_do_not_echo() {
        let mut g=Gba::new();
        g.open_bus=0x89ab_cdef;
        g.write32(0x0400_00b0,0x0200_1234);
        g.write32(0x0400_00b4,0x0300_5678);
        g.write16(0x0400_00b8,0x1234);
        g.write16(0x0400_00ba,0x0400);
        assert_eq!(g.read32(0x0400_00b0),0x89ab_cdef);
        assert_eq!(g.read32(0x0400_00b4),0x89ab_cdef);
        assert_eq!(g.read16(0x0400_00b8),0);
        assert_eq!(g.read16(0x0400_00ba),0x0400);
    }

    #[test]
    fn sound_fifos_are_write_only() {
        let mut g=Gba::new();
        g.open_bus=0x7654_3210;
        g.write32(0x0400_00a0,0x0403_0201);
        g.write32(0x0400_00a4,0x0807_0605);
        assert_eq!(g.fifo_a.iter().copied().collect::<Vec<_>>(),vec![1,2,3,4]);
        assert_eq!(g.fifo_b.iter().copied().collect::<Vec<_>>(),vec![5,6,7,8]);
        assert_eq!(g.read32(0x0400_00a0),0x7654_3210);
        assert_eq!(g.read32(0x0400_00a4),0x7654_3210);
    }

    #[test]
    fn disabled_sound_master_holds_psg_registers_reset() {
        let mut g=Gba::new();
        g.write16(0x0400_0084,0xff80);
        assert_eq!(g.read16(0x0400_0084),0x0080);
        g.write8(0x0400_0084,0);
        g.write16(0x0400_0062,0xf080);
        assert_eq!(g.read16(0x0400_0062),0);
        g.write8(0x0400_0084,0x80);g.write16(0x0400_0062,0xf080);
        assert_eq!(g.read16(0x0400_0062),0xf080);
        g.psg_clock=123;g.psg_length[0]=7;g.wave_ram[0]=0x5a;
        g.audio_hp_x=[1,2];g.audio_hp_y=[3,4];g.audio_delay=[[5;3],[6;3]];g.audio_delay_pos=2;
        g.write8(0x0400_0084,0);
        assert_eq!(g.read16(0x0400_0062),0);
        assert_eq!(g.psg_clock,0);assert_eq!(g.psg_length,[0;4]);
        assert_eq!(g.wave_ram[0],0x5a,"power-off preserves wave RAM");
        assert_eq!(g.audio_hp_x,[1,2]);assert_eq!(g.audio_hp_y,[3,4]);
        assert_eq!(g.audio_delay,[[5;3],[6;3]]);assert_eq!(g.audio_delay_pos,2);
    }

    #[test]
    fn disabled_sound_master_mutes_direct_sound_output() {
        let mut g=Gba::new();g.audio_pairs=2;g.audio[..4].copy_from_slice(&[100,-100,200,-200]);
        g.io[0x82]=0xff;g.io[0x83]=0xff;g.finish_audio();
        assert_eq!(&g.audio[..4],&[0;4]);
    }

    #[test]
    fn soundbias_still_drives_dac_with_sound_master_off() {
        let mut g=Gba::new();g.reset();g.write16(0x0400_0088,0);g.audio_pairs=4;g.audio[..8].fill(1234);
        g.finish_audio();
        assert_eq!(g.audio[6],-16320);
        assert_eq!(g.psg_clock,0,"the powered-off frame sequencer remains stopped");
    }

    #[test]
    fn high_pass_filter_retains_fractional_capacitor_state() {
        let mut g=Gba::new();
        g.reset();g.audio_pairs=5;g.audio[..10].fill(0);g.audio[0]=64;
        g.mix_psg();
        assert_eq!(g.audio[8],0);
        assert_eq!(g.audio_hp_y[0],-63,"a decayed DAC impulse remains in fractional Q8 filter state");
    }

    #[test]
    fn soundbias_pwm_modes_keep_the_resampled_abi_rate() {
        let mut g=Gba::new();
        for mode in 0..4 {
            g.write16(0x0400_0088,0x0200|(mode<<14));
            assert_eq!(g.read16(0x0400_0088),0x0200|(mode<<14));
            assert_eq!(emu_audio_rate(),32768);
        }
    }

    #[test]
    fn soundbias_bounds_the_final_dac_sum() {
        let mut g=Gba::new();g.reset();
        assert_eq!(g.dac_clip(i32::MIN),-16384);
        assert_eq!(g.dac_clip(i32::MAX),16320);
        g.write16(0x0400_0088,0x0100);
        assert_eq!(g.dac_clip(-9000),-16384);
        assert_eq!(g.dac_clip(0),-8192,"bias changes shift the physical DAC level before analog filtering");
        assert_eq!(g.dac_clip(30000),16320);
    }

    #[test]
    fn soundbias_resolution_quantizes_the_pwm_level() {
        let mut g=Gba::new();g.reset();
        for (mode,step) in [(0,64),(1,128),(2,256),(3,512)] {
            g.write16(0x0400_0088,0x0200|(mode<<14));
            assert_eq!(g.dac_clip(step-1),0);
            assert_eq!(g.dac_clip(step),step);
        }
    }

    #[test]
    fn high_rate_pwm_subsamples_preserve_psg_pitch() {
        let setup=|mode:u16|{let mut g=Gba::new();g.reset();g.write8(0x0400_0084,0x80);g.write16(0x0400_0088,0x0200|(mode<<14));g.io[0x63]=0xf0;g.io[0x64]=0xf0;g.io[0x65]=7;g.psg_active[0]=true;g.audio_pairs=1;g};
        let mut normal=setup(0);normal.psg_sample();
        let mut fast=setup(3);fast.mix_psg();
        assert_eq!(fast.psg_phase[0],normal.psg_phase[0],"eight PWM substeps cover one output-sample interval");
        assert_eq!(fast.psg_clock,1,"the frame sequencer remains clocked at the ABI sample rate");
        let slices=[Gba::phase_slice(10,3,0),Gba::phase_slice(10,3,1),Gba::phase_slice(10,3,2)];
        assert_eq!(slices,[3,3,4]);assert_eq!(slices.iter().sum::<u64>(),10);
    }

    #[test]
    fn high_rate_pwm_averages_direct_sound_timer_edges() {
        let mut g=Gba::new();g.reset();g.timer_base[0]=0xfe00;g.timer_reload[0]=0xfe00;g.io[0x102]=0x80;
        g.fifo_a.push_back(8);
        assert_eq!(g.direct_sample(0x0300,8),[64,64],"the final of eight PWM substeps contributes one eighth of the new FIFO level");
        assert_eq!(g.fifo_hold[0],8);
    }

    #[test]
    fn direct_sound_preserves_residual_phase_above_pwm_rate() {
        let mut g=Gba::new();g.reset();g.timer_base[0]=0xffca;g.timer_reload[0]=0xffca;g.io[0x102]=0x80;
        g.fifo_a.extend(1..=16);
        g.direct_sample(0x0300,8); // 512 CPU clocks, nine 54-clock overflows
        assert_eq!(g.fifo_hold[0],9);
        assert_eq!(g.fifo_a.front(),Some(&10));
        assert_eq!(g.fifo_phase[0],26*32768,"sub-PWM timer remainder carries into the next output sample");
    }

    #[test]
    fn run_frame_emits_fully_mixed_psg_audio() {
        let mut g=Gba::new();g.reset();g.frame_no=3;g.halted=true;g.write8(0x0400_0084,0x80);g.write16(0x0400_0080,0x1177);
        g.io[0x62]=0x80;g.io[0x63]=0xf0;g.io[0x64]=0;g.io[0x65]=0;g.psg_active[0]=true;g.psg_env_vol[0]=15;
        g.run_frame();
        assert!(g.audio[..g.audio_pairs*2].iter().any(|&sample|sample!=0));
    }

    #[test]
    fn soundbias_shift_reaches_the_analog_high_pass_filter() {
        let mut g=Gba::new();g.reset();g.write16(0x0400_0088,0);
        g.audio_pairs=4;g.audio[..8].fill(0);g.mix_psg();
        assert_eq!(g.audio[6],-16320);
        assert_eq!(g.audio_hp_x[0],-16384);
    }

    #[test]
    fn disabled_sound_master_does_not_consume_or_dma_fifos() {
        let mut g=Gba::new();g.frame_no=3;g.halted=true;
        g.fifo_a.extend((0..17).map(|v|v as i8));g.timer_base[0]=0xffff;g.timer_reload[0]=0xffff;
        g.timer_start[0]=g.cycles;g.io[0x102]=0x80;g.io[0x82]=0x01;g.io[0x84]=0;
        g.run_frame();
        assert_eq!(g.fifo_a.len(),17);
        assert_eq!(g.fifo_phase[0],0);
        assert_eq!(g.fifo_hold[0],0);
    }

    #[test]
    fn direct_sound_honors_countup_timer_parent_and_period() {
        let setup=||{let mut g=Gba::new();g.frame_no=3;g.halted=true;g.io[0x84]=0x80;g.write16(0x0400_0082,0x0400);g.fifo_a.extend((0..17).map(|v|v as i8));g.timer_base[1]=0xff00;g.timer_reload[1]=0xff00;g.timer_start[1]=g.cycles;g.io[0x106]=0x84;g};
        let mut stopped=setup();stopped.run_frame();
        assert_eq!(stopped.fifo_a.len(),17,"count-up Timer 1 cannot advance while Timer 0 is stopped");
        let mut running=setup();running.timer_base[0]=0xffff;running.timer_reload[0]=0xffff;running.timer_start[0]=running.cycles;running.io[0x102]=0x83;running.run_frame();
        assert_eq!(running.fifo_a.len(),16,"Timer 1 period is its count span multiplied by the Timer 0 overflow period");
    }

    #[test]
    fn restarting_or_reclocking_timer_resets_selected_fifo_phase() {
        let mut g=Gba::new();g.write16(0x0400_0082,0x4000);
        g.fifo_phase=[123,456];g.write8(0x0400_0102,0x80);
        assert_eq!(g.fifo_phase,[0,456]);
        g.fifo_phase=[111,222];g.write8(0x0400_0102,0xc0);
        assert_eq!(g.fifo_phase,[111,222],"changing only the IRQ bit leaves timer phase intact");
        g.write8(0x0400_0106,0x80);
        assert_eq!(g.fifo_phase,[111,0]);
        g.cycles=131;assert_eq!(g.timer_value(1),0x0080);
        g.fifo_phase=[333,444];g.write8(0x0400_0106,0x81);
        assert_eq!(g.fifo_phase,[333,0],"prescaler changes restart the selected timer phase");
        assert_eq!(g.timer_base[1],0x0082,"reclocking materializes two final ticks from the old clock");
    }

    #[test]
    fn changing_direct_sound_timer_adopts_only_its_live_phase() {
        let mut g=Gba::new();g.write8(0x0400_0084,0x80);
        g.fifo_phase=[123,456];g.write8(0x0400_0083,4);
        assert_eq!(g.fifo_phase,[0,456]);
        g.fifo_phase=[111,222];g.write8(0x0400_0083,0x44);
        assert_eq!(g.fifo_phase,[111,0]);
        g.fifo_phase=[333,444];g.write8(0x0400_0083,0x44);
        assert_eq!(g.fifo_phase,[333,444],"rewriting the same selectors preserves both phases");

        let mut live=Gba::new();live.write16(0x0400_0104,0xff00);live.write8(0x0400_0106,0x80);
        live.cycles=131;live.fifo_phase=[7,9];live.write8(0x0400_0083,4);
        assert_eq!(live.fifo_phase,[128*32768,9],"a selector change uses the new timer's progress toward overflow");

        let mut cascade=Gba::new();cascade.write16(0x0400_0100,0xff00);cascade.write8(0x0400_0102,0x80);
        cascade.write16(0x0400_0104,0xfffe);cascade.write8(0x0400_0106,0x84);cascade.cycles=131;
        cascade.write8(0x0400_0083,4);
        assert_eq!(cascade.fifo_phase[0],128*32768,"a count-up timer includes its parent's partial period");
    }

    #[test]
    fn fifo_reset_preserves_running_timer_phase() {
        let mut g=Gba::new();g.fifo_a.push_back(1);g.fifo_b.push_back(2);g.fifo_hold=[3,4];g.fifo_phase=[123,456];
        g.write16(0x0400_0082,0x8800);
        assert!(g.fifo_a.is_empty()&&g.fifo_b.is_empty());
        assert_eq!(g.fifo_hold,[0,0]);
        assert_eq!(g.fifo_phase,[123,456],"FIFO reset does not restart either selected timer");
    }

    #[test]
    fn undrained_audio_accumulates_across_frames() {
        let mut g=Gba::new();g.reset();g.frame_no=3;g.halted=true;
        g.run_frame();let first=g.audio_pairs;
        g.run_frame();let second=g.audio_pairs;
        assert!(first>0&&second>first);
        assert!(g.audio[..second*2].iter().all(|&sample|sample==0));

        g.audio=vec![11,22];g.reserve_audio_pairs(3);
        assert!(g.audio.len()>=6);assert_eq!(&g.audio[..2],&[11,22],"growing the ABI buffer preserves every undrained sample");
    }

    #[test]
    fn startup_frames_remain_forced_white_during_boot_latency() {
        let mut g=Gba::new();g.reset();
        for _ in 0..3{
            g.run_frame();
            assert!(g.fb.iter().all(|&p|p==0xffff_ffff));
        }
    }

    #[test]
    fn forced_blank_release_preserves_scanned_rows() {
        let mut g=Gba::new();g.reset();g.cycles=15*1232;
        g.write8(0x0400_0000,0);
        g.render();
        assert!(g.fb[..15*W].iter().all(|&p|p==0xffff_ffff));
        assert!(g.fb[15*W..].iter().all(|&p|p==0xff00_0000));
    }

    #[test]
    fn forced_blank_entry_preserves_scanned_rows() {
        let mut g=Gba::new();g.reset();g.io[0]=0;g.cycles=15*1232;
        g.write8(0x0400_0000,0x80);
        g.render();
        assert!(g.fb[..15*W].iter().all(|&p|p==0xff00_0000));
        assert!(g.fb[15*W..].iter().all(|&p|p==0xffff_ffff));
    }

    #[test]
    fn psg_write_only_fields_do_not_echo() {
        let mut g=Gba::new();g.write8(0x0400_0084,0x80);
        g.write16(0x0400_0062,0xffff);g.write16(0x0400_0064,0x7fff);
        assert_eq!(g.read16(0x0400_0062),0xffc0);
        assert_eq!(g.read16(0x0400_0064),0x4000);
        g.write16(0x0400_006c,0x47ff);
        assert_eq!(g.read16(0x0400_006c),0x4000);
        g.write16(0x0400_0072,0xffff);g.write16(0x0400_0074,0x7fff);
        assert_eq!(g.read16(0x0400_0072),0xe000);
        assert_eq!(g.read16(0x0400_0074),0x4000);
        g.write16(0x0400_0078,0xffff);
        assert_eq!(g.io[0x78],0x3f);assert_eq!(g.read8(0x0400_0078),0);
    }

    #[test]
    fn ppu_write_only_registers_keep_internal_values() {
        let mut g=Gba::new();
        g.open_bus=0x89ab_cdef;
        g.write16(0x0400_0010,0x1234);
        g.write32(0x0400_0028,0x0567_89ab);
        g.write16(0x0400_0040,0xcafe);
        g.write16(0x0400_004c,0x4321);
        g.write16(0x0400_0054,0x0010);
        assert_eq!(g.io16_raw(0x10),0x1234);
        assert_eq!(g.io32_raw(0x28),0x0567_89ab);
        assert_eq!(g.io16_raw(0x40),0xcafe);
        assert_eq!(g.read16(0x0400_0010),0xcdef);
        assert_eq!(g.read32(0x0400_0028),0x89ab_cdef);
        assert_eq!(g.read16(0x0400_0040),0xcdef);
        assert_eq!(g.io16_raw(0x4c),0x4321);
        assert_eq!(g.io16_raw(0x54),0x0010);
        assert_eq!(g.read16(0x0400_004c),0);
        assert_eq!(g.read16(0x0400_0054),0);
        g.write16(0x0400_004e,0xcafe);g.write16(0x0400_0056,0xbeef);
        assert_eq!(g.read16(0x0400_004e),0);assert_eq!(g.read16(0x0400_0056),0);

        g.write16(0x0400_0004,0xffff);
        g.write16(0x0400_0008,0xffff);
        g.write16(0x0400_0048,0xffff);
        g.write16(0x0400_004a,0xffff);
        g.write16(0x0400_0050,0xffff);
        g.write16(0x0400_0052,0xffff);
        g.write16(0x0400_0054,0xffff);
        assert_eq!(g.io[4],0x38);
        assert_eq!(g.io16_raw(8),0xdfcf);
        assert_eq!(g.io16_raw(0x48),0x3f3f);
        assert_eq!(g.io16_raw(0x4a),0x3f3f);
        assert_eq!(g.io16_raw(0x50),0x3fff);
        assert_eq!(g.io16_raw(0x52),0x1f1f);
        assert_eq!(g.io16_raw(0x54),0x001f);
    }

    #[test]
    fn green_swap_exchanges_final_pixel_green_channels() {
        let mut g=Gba::new();
        g.reset();
        g.write16(0x0400_0000,0x0403);
        g.write16(0x0600_0000,1|(2<<5)|(3<<10));
        g.write16(0x0600_0002,4|(5<<5)|(6<<10));
        g.render();let a=g.fb[0];let b=g.fb[1];
        g.write16(0x0400_0002,0xffff);
        assert_eq!(g.read16(0x0400_0002),1);
        g.render();
        assert_eq!(g.fb[0]&0x0000_ff00,b&0x0000_ff00);
        assert_eq!(g.fb[1]&0x0000_ff00,a&0x0000_ff00);
        assert_eq!(g.fb[0]&!0x0000_ff00,a&!0x0000_ff00);
        assert_eq!(g.fb[1]&!0x0000_ff00,b&!0x0000_ff00);
    }

    #[test]
    fn mode_four_palette_index_zero_is_an_opaque_bitmap_pixel() {
        let mut g=Gba::new();
        g.write16(0x0400_0020,0x0100);g.write16(0x0400_0026,0x0100);
        g.write16(0x0500_0000,0x4210);g.vram[0]=0;
        assert_eq!(g.bitmap_bg_pixel(4,0,0,0x0404),Some((0x4210,0)));
        g.write16(0x0400_0000,0x1404); // mode 4, BG2 and OBJ enabled
        g.write16(0x0700_0000,0);g.write16(0x0700_0002,0);g.write16(0x0700_0004,0x0600); // OBJ tile 512, priority 1
        g.vram[0x14000]=1;g.write16(0x0500_0202,0x001f);
        g.render();
        assert_eq!(g.fb[0],Gba::rgba(0x4210),"bitmap index zero must cover the lower-priority OBJ");
    }

    #[test]
    fn invalid_window_end_clamps_instead_of_wrapping() {
        let mut g=Gba::new();
        g.write16(0x0400_0048,1);
        g.write16(0x0400_004a,2);
        g.write16(0x0400_0040,(200<<8)|10);
        g.write16(0x0400_0044,160);
        assert_eq!(g.window_mask(5,10,0x2000),2);
        assert_eq!(g.window_mask(220,10,0x2000),1);

        g.write16(0x0400_0040,(20<<8)|250);
        assert_eq!(g.window_mask(10,10,0x2000),2);
        assert_eq!(g.window_mask(100,10,0x2000),1);

        g.write16(0x0400_0044,(100<<8)|20);
        assert_eq!(g.window_mask(100,10,0x2000),2);
        assert_eq!(g.window_mask(100,120,0x2000),1);
    }

    #[test]
    fn obj_window_requires_obj_display_enable() {
        let mut g=Gba::new();
        g.write16(0x0700_0000,0x0800);
        g.write16(0x0700_0002,0);
        g.write16(0x0700_0004,0);
        g.vram[0x10000]=1;
        g.write16(0x0400_004a,0x0102);
        assert_eq!(g.window_mask(0,0,0x8000),2);
        assert_eq!(g.window_mask(0,0,0x9000),1);
    }

    #[test]
    fn double_size_affine_obj_wraps_instead_of_drawing_both_y_segments() {
        let mut g=Gba::new();g.vram[0x10000..].fill(0x11);g.write16(0x0500_0202,0x001f);
        g.write16(0x0700_0000,150|0x0300); // affine, double-size, Y=150
        g.write16(0x0700_0002,0xc000);     // 64x64 square at X=0
        g.write16(0x0700_0004,0);
        g.write16(0x0700_0006,128);g.write16(0x0700_000e,0);
        g.write16(0x0700_0016,0);g.write16(0x0700_001e,128); // half-scale fills 128px box
        assert!(g.obj_pixel(0,0,0,false).is_some(),"wrapped top segment remains visible");
        assert!(g.obj_pixel(0,150,0,false).is_none(),"GBA does not also draw the nominal bottom segment");
        assert!(g.obj_limit(0,0)>0);assert_eq!(g.obj_limit(150,0),128);
    }

    #[test]
    fn overlapping_objs_use_oam_order_not_bg_priority_bits() {
        let mut g=Gba::new();
        g.vram[0x10000..0x10020].fill(0x11);g.vram[0x10020..0x10040].fill(0x22);
        g.write16(0x0500_0202,0x001f);g.write16(0x0500_0204,0x03e0);
        g.write16(0x0700_0000,0);g.write16(0x0700_0002,0);g.write16(0x0700_0004,3<<10);
        g.write16(0x0700_0008,0);g.write16(0x0700_000a,0);g.write16(0x0700_000c,1);
        assert_eq!(g.obj_pixel(0,0,0,false),Some((0x001f,3,false)),"OBJ0 wins even when OBJ1 has higher background priority");
    }

    #[test]
    fn losing_obj_is_not_an_alpha_blending_second_layer() {
        let mut g=Gba::new();g.write16(0x0400_0000,0x1000);
        g.vram[0x10000..0x10020].fill(0x11);g.vram[0x10020..0x10040].fill(0x22);
        g.write16(0x0500_0202,0x001f);g.write16(0x0500_0204,0x03e0);
        g.write16(0x0700_0000,0x0400);g.write16(0x0700_0002,0);g.write16(0x0700_0004,0);
        g.write16(0x0700_0008,0);g.write16(0x0700_000a,0);g.write16(0x0700_000c,1);
        g.write16(0x0400_0050,1<<12);g.write16(0x0400_0052,0x0808);
        g.render();assert_eq!(g.fb[0],Gba::rgba(0x001f));
    }

    #[test]
    fn background_can_hide_oam_winner_without_revealing_later_obj() {
        let mut g=Gba::new();g.write16(0x0400_0000,0x1100); // BG0 and OBJ
        g.vram[0x10000..0x10020].fill(0x11);g.vram[0x10020..0x10040].fill(0x22);
        g.write16(0x0500_0202,0x001f);g.write16(0x0500_0204,0x03e0);
        g.write16(0x0700_0000,0);g.write16(0x0700_0002,0);g.write16(0x0700_0004,3<<10);
        g.write16(0x0700_0008,0);g.write16(0x0700_000a,0);g.write16(0x0700_000c,1);
        g.write16(0x0400_0008,2);g.vram[0]=1;g.vram[32]=3;g.write16(0x0500_0006,0x7c00);
        g.render();assert_eq!(g.fb[0],Gba::rgba(0x7c00));
    }

    #[test]
    fn obj_evaluation_stops_at_scanline_cycle_budget() {
        let mut g=Gba::new();
        for n in 0..19{g.write16(0x0700_0000+n*8,0);g.write16(0x0700_0002+n*8,0xc000)}
        assert_eq!(g.obj_limit(0,0),18);
        assert_eq!(g.obj_limit(0,0x20),14);
        g.write16(0x0700_0000,0x0200);
        assert_eq!(g.obj_limit(0,0),26,"disabled OBJs consume no evaluation time");
    }

    #[test]
    fn prohibited_obj_mode_is_not_rendered() {
        let mut g=Gba::new();
        for n in 0..128{g.write16(0x0700_0000+n*8,0x0200)}
        g.vram[0x10000]=1;g.write16(0x0500_0202,0x001f);
        g.write16(0x0700_0000,0x0c00);
        assert!(g.obj_pixel(0,0,0x1000,false).is_none());
        g.write16(0x0700_0000,0);
        assert_eq!(g.obj_pixel(0,0,0x1000,false).unwrap().0,0x001f);
    }

    #[test]
    fn unreachable_vcount_compare_does_not_request_irq() {
        let mut g=Gba::new();
        g.frame_no=3;g.halted=true;
        g.io[4]=0x20;g.io[5]=228;
        g.run_frame();
        assert_eq!(g.read16(0x0400_0202)&4,0);
        g.io[5]=227;
        g.run_frame();
        assert_ne!(g.read16(0x0400_0202)&4,0);
    }

    #[test]
    fn normal_sio_transfer_completes_without_peer() {
        let mut g=Gba::new();
        g.reset();
        g.write16(0x0400_012a,0x12);
        g.write16(0x0400_0128,0x4081);
        assert_eq!(g.read16(0x0400_0128)&0x84,0x84);
        assert_eq!(g.sio_end,g.cycles+512);
        let deadline=g.sio_end;g.cycles+=10;g.write8(0x0400_0129,0);g.write8(0x0400_0129,0x40);
        assert_eq!(g.sio_end,deadline,"normal-mode IRQ writes do not restart an active transfer");
        g.write16(0x0400_0128,0x4081);assert_eq!(g.sio_end,deadline,"halfword rewrites are not new Start edges");
        g.cycles=deadline-1;g.update_sio();
        assert_ne!(g.read16(0x0400_0128)&0x80,0);
        g.cycles+=1;g.update_sio();
        assert_eq!(g.read16(0x0400_0128)&0x80,0);
        assert_eq!(g.read16(0x0400_012a)&0xff,0xff);
        assert_ne!(g.read16(0x0400_0202)&0x80,0);

        g.write16(0x0400_0128,0x0080);
        assert_eq!(g.sio_end,0);
        g.cycles+=10_000;g.update_sio();
        assert_ne!(g.read16(0x0400_0128)&0x80,0,"external clock needs a peer");
        g.write16(0x0400_0128,0x2080);
        assert_eq!(g.read16(0x0400_0128)&0x7c,0,"no cable is parent/not-ready");
        assert_ne!(g.sio_end,0,"lone parent completes after the multiplayer timeout");
        g.write16(0x0400_0128,0);
        assert_ne!(g.read16(0x0400_0128)&4,0,"normal-mode SI floats high");
    }

    #[test]
    fn siodata8_ignores_upper_byte_without_truncating_multiplayer_send() {
        let mut g=Gba::new();
        g.write16(0x0400_012a,0xab5a);
        assert_eq!(g.read16(0x0400_012a),0x005a,"normal 8-bit mode exposes only SIODATA8's low byte");
        g.write8(0x0400_0129,0x20);
        g.write16(0x0400_012a,0xab5a);
        assert_eq!(g.read16(0x0400_012a),0xab5a,"multiplayer mode aliases the full 16-bit SIOMLT_SEND register");
        g.write8(0x0400_0129,0x30);
        g.write16(0x0400_012a,0xcd69);
        assert_eq!(g.read16(0x0400_012a),0x0069,"UART also uses only the low byte of SIODATA8");
    }

    #[test]
    fn normal_sio_32bit_fast_clock_uses_thirty_two_bit_period() {
        let mut g=Gba::new();g.write32(0x0400_0120,0x1234_5678);
        g.write16(0x0400_0128,0x5083); // 32-bit, fast internal clock, IRQ
        assert_eq!(g.sio_end,g.cycles+32*8);
        g.cycles=g.sio_end;g.update_sio();
        assert_eq!(g.read32(0x0400_0120),0xffff_ffff);
        assert_eq!(g.read16(0x0400_0128)&0x80,0);
        assert_ne!(g.read16(0x0400_0202)&0x80,0);

        g.write16(0x0400_0128,0x1082); // external clock: Start remains pending
        assert_eq!(g.sio_end,0);
        assert_ne!(g.read16(0x0400_0128)&0x80,0);
    }

    #[test]
    fn halted_scheduler_stops_at_serial_completion_deadline() {
        let mut g=Gba::new();g.cycles=100;g.sio_end=109;g.halted=true;
        assert_eq!(g.halt_slice_end(1000),109);
        g.sio_end=0;g.timer_base[0]=0xfff8;g.timer_reload[0]=0xfff8;g.timer_start[0]=g.cycles;g.io[0x102]=0xc0;
        assert_eq!(g.halt_slice_end(1000),108,"an IRQ-enabled timer overflow is an exact HALT wake deadline");
        g.halt_stop=true;
        assert_eq!(g.halt_slice_end(1000),164,"STOP freezes the serial clock instead of scheduling its old deadline");
    }

    #[test]
    fn multiplayer_parent_completes_without_children() {
        let mut g=Gba::new();g.reset();g.write16(0x0400_0128,0x2000);
        assert_eq!(g.read16(0x0400_0128)&0x0c,0,"no cable reports parent/not-ready");
        assert_eq!(g.read16(0x0400_0134)&1,1,"idle multiplayer SC is high");
        g.write16(0x0400_012a,0x1234);
        g.write16(0x0400_0128,0x6080);
        assert_ne!(g.sio_end,0);assert!(g.io[0x120..0x128].iter().all(|&v|v==0xff));
        g.write16(0x0400_012a,0x5678);
        assert_eq!(g.read16(0x0400_0134)&1,0,"SC is low while busy");
        g.cycles=g.sio_end;g.update_sio();
        assert_eq!(g.read16(0x0400_0128)&0xc0,0);
        assert_eq!(g.read16(0x0400_0134)&1,1);
        assert_eq!(g.read16(0x0400_0120),0x1234);
        assert_eq!(g.read16(0x0400_0122),0xffff);
        assert_ne!(g.read16(0x0400_0202)&0x80,0);
        let mut h=Gba::new();h.reset();h.write8(0x0400_0129,0x20);h.write16(0x0400_012a,0x5678);
        h.write8(0x0400_0128,0x80);
        assert_ne!(h.sio_end,0,"a low-byte Start write begins multiplayer transfer");
        let deadline=h.sio_end;h.cycles+=10;h.write8(0x0400_0129,0x60);
        assert_eq!(h.sio_end,deadline,"changing IRQ enable while busy does not restart the transfer");
        h.write16(0x0400_0128,0x6080);assert_eq!(h.sio_end,deadline);
        h.cycles=h.sio_end;h.update_sio();assert_eq!(h.read16(0x0400_0120),0x5678);
    }

    #[test]
    fn uart_preserves_control_bits_and_reports_empty_receiver() {
        let mut g=Gba::new();g.reset();
        g.write16(0x0400_0128,0x3c8f);
        assert_eq!(g.read16(0x0400_0128),0x3caf);
        g.write8(0x0400_0128,0x8c);
        assert_eq!(g.read8(0x0400_0128),0xac);
        g.io[0x128]|=0x40;
        assert_ne!(g.data_read16(0x0400_0128)&0x40,0,"UART error is visible to the read that acknowledges it");
        assert_eq!(g.read8(0x0400_0128)&0x40,0,"reading SIOCNT clears the UART error flag");
        g.io[0x128]|=0x40;g.write8(0x0400_0128,0x80);
        assert_ne!(g.read8(0x0400_0128)&0x40,0,"writes cannot clear the read-only error flag");
        g.data_read8(0x0400_0129);
        assert_eq!(g.read8(0x0400_0128)&0x40,0,"a high-lane byte read still acknowledges the 16-bit SIOCNT register");
        assert_eq!(g.sio_end,0,"UART does not use normal/multiplayer start timing");
        g.write8(0x0400_0128,0x88); // blind send; there is no linked peer to assert CTS
        g.write8(0x0400_0129,0x7c); // UART, send enabled, completion IRQ
        g.write8(0x0400_012a,0x5a);
        assert_ne!(g.read8(0x0400_0128)&0x10,0,"a queued UART byte sets send-full");
        assert_ne!(g.read16(0x0400_0202)&0x80,0,"UART IRQ fires when send-full becomes set");
        g.write16(0x0400_0202,0x80);
        g.write8(0x0400_012b,0xff);assert_eq!(g.read8(0x0400_012b),0,"the unused upper data byte is hardwired low");
        assert_eq!(g.sio_end,g.cycles+10*1748,"8-bit UART frame includes start and stop bits");
        assert_ne!(g.read16(0x0400_0134)&1,0,"an absent UART peer leaves the external CTS/SC pin high while sending");
        g.cycles=g.sio_end;g.update_sio();
        assert_eq!(g.read8(0x0400_0128)&0x10,0);assert_eq!(g.read16(0x0400_0202)&0x80,0,"send completion does not raise the set-edge IRQ");

        g.write8(0x0400_0129,0x78);g.write8(0x0400_012a,0xa5); // send disabled
        assert_eq!(g.sio_end,0);assert_ne!(g.read8(0x0400_0128)&0x10,0);
        g.write8(0x0400_0129,0x7c); // enabling send starts the queued byte
        assert_eq!(g.sio_end,g.cycles+10*1748);assert_ne!(g.read8(0x0400_0128)&0x10,0);
        g.write8(0x0400_0129,0);assert_eq!(g.sio_end,0,"leaving UART mode cancels its serial deadline");

        g.write8(0x0400_0128,0x8c);g.write8(0x0400_0129,0x7c);g.write8(0x0400_012a,0x33);
        assert_eq!(g.sio_end,0,"CTS-gated UART waits when no peer drives SC low");
        g.write8(0x0400_0128,0x88);
        assert_ne!(g.sio_end,0,"switching a queued byte to blind-send begins transmission");
    }

    #[test]
    fn uart_fifo_moves_first_byte_directly_into_shift_register() {
        let mut g=Gba::new();g.reset();
        g.write8(0x0400_0129,0x7d); // UART, FIFO, send and IRQ enabled
        g.write8(0x0400_0128,0x88); // blind send
        g.write8(0x0400_012a,0x5a);
        assert_ne!(g.sio_end,0);
        assert_eq!(g.read8(0x0400_0128)&0x10,0,"the FIFO is empty after its first byte enters the shift register");
        assert_eq!(g.read16(0x0400_0202)&0x80,0,"an empty transmit FIFO does not raise the full-flag IRQ");
    }

    #[test]
    fn uart_fifo_writes_do_not_acknowledge_a_pending_serial_irq() {
        let mut g=Gba::new();g.reset();
        g.write8(0x0400_0129,0x7d);g.write8(0x0400_0128,0x88);
        g.io[0x202]|=0x80;
        g.write8(0x0400_012a,0x5a); // shift register
        g.write8(0x0400_012a,0x6b); // non-full FIFO
        assert_ne!(g.read16(0x0400_0202)&0x80,0,"only an IF write may acknowledge the old request");
    }

    #[test]
    fn uart_fifo_holds_four_bytes_and_drains_each_frame() {
        let mut g=Gba::new();g.reset();
        g.write8(0x0400_0129,0x7d);g.write8(0x0400_0128,0x88);
        g.write8(0x0400_012a,0x10); // active shift register
        for v in 0x20..0x24 {g.write8(0x0400_012a,v)}
        assert_eq!(g.sio_send>>13,4);
        assert_ne!(g.read8(0x0400_0128)&0x10,0,"four queued bytes fill the transmit FIFO");
        assert_ne!(g.read16(0x0400_0202)&0x80,0,"becoming full raises the enabled UART IRQ");
        for remaining in (0..4).rev() {
            g.cycles=g.sio_end;g.update_sio();
            assert_eq!(g.sio_send>>13,remaining);
            assert_ne!(g.sio_end,0,"the next queued byte starts without software intervention");
        }
        g.cycles=g.sio_end;g.update_sio();
        assert_eq!(g.sio_end,0);assert_eq!(g.read8(0x0400_0128)&0x10,0);
    }

    #[test]
    fn uart_fifo_state_does_not_corrupt_normal_serial_data() {
        let mut g=Gba::new();g.reset();
        g.write32(0x0400_0124,0xa1b2_c3d4);
        g.write8(0x0400_0129,0x7d);g.write8(0x0400_0128,0x88);
        for v in 0..5 {g.write8(0x0400_012a,v)}
        assert_eq!(g.read32(0x0400_0124),0xa1b2_c3d4,"FIFO bookkeeping must remain outside guest-visible SIODATA32");
        g.write8(0x0400_0129,0x30); // disabling FIFO resets its contents
        assert_eq!(g.sio_send>>13,0);
    }

    #[test]
    fn joybus_control_acknowledges_flags_and_tracks_local_reply() {
        let mut g=Gba::new();g.io[0x140]=7;
        g.write16(0x0400_0140,0xff41);
        assert_eq!(g.read16(0x0400_0140),0x0046);
        g.write8(0x0400_0140,2);
        assert_eq!(g.read8(0x0400_0140),4,"write-one clears only selected flag");
        g.write32(0x0400_0154,0x1122_3344);
        assert_eq!(g.read32(0x0400_0154),0x1122_3344);
        assert_ne!(g.read8(0x0400_0158)&2,0,"reply write marks remote receive status");
        g.write16(0x0400_0158,0xffff);
        assert_eq!(g.read16(0x0400_0158),0x0032);
        g.io[0x158]|=8;g.io[0x150]=0x5a;
        assert_eq!(g.data_read8(0x0400_0150),0x5a);
        assert_eq!(g.read8(0x0400_0158)&8,0,"CPU reads of JOY_RECV acknowledge remote send status");
        g.io[0x158]|=8;g.data_read32(0x0400_0150);
        assert_eq!(g.read8(0x0400_0158)&8,0,"wide JOY_RECV reads have the same side effect");
    }


    #[test]
    fn register_ram_reset_uses_general_purpose_sio_mode() {
        let mut g=Gba::new();
        g.reset();
        g.io[0x120..0x124].copy_from_slice(&[1,2,3,4]);
        g.r[0]=0;g.swi(1);
        assert_eq!(&g.io[0x120..0x124],&[0,0,3,4]);
        assert_eq!(g.io16_raw(0),0x0080);

        g.io[0x120..0x12c].fill(0xaa);
        g.io[0x140..0x15c].fill(0xbb);
        g.sio_end=123;
        g.r[0]=32;g.swi(1);
        assert!(g.io[0x120..0x12c].iter().all(|&v|v==0));
        assert!(g.io[0x140..0x15c].iter().all(|&v|v==0));
        assert_eq!(g.io16_raw(0x134),0x8000);
        assert_eq!(g.sio_end,0);
        g.write16(0x0400_0128,0x4081);
        assert_eq!(g.sio_end,0,"SIOCNT is inactive in general-purpose mode");
        g.write16(0x0400_0134,0);
        g.write16(0x0400_0128,0x4081);
        assert_ne!(g.sio_end,0);

        g.fifo_a.push_back(7);g.fifo_phase=[11,12];g.fifo_hold=[3,4];
        g.psg_active=[true,true];g.wave_active=true;g.noise_active=true;
        g.wave_ram.fill(0xaa);g.noise_lfsr=3;g.psg_clock=99;
        g.audio_hp_x=[1,2];g.audio_hp_y=[3,4];g.audio_delay=[[5;3],[6;3]];g.audio_delay_pos=2;
        g.r[0]=64;g.swi(1);
        assert!(g.fifo_a.is_empty()&&g.fifo_b.is_empty());
        assert_eq!(g.fifo_phase,[0;2]);assert_eq!(g.fifo_hold,[0;2]);
        assert_eq!(g.psg_active,[false;2]);assert!(!g.wave_active&&!g.noise_active);
        assert!(g.wave_ram.iter().all(|&v|v==0));
        assert_eq!(g.noise_lfsr,0x4000);assert!(!g.noise_output);assert_eq!(g.psg_clock,0);
        assert_eq!(g.audio_hp_x,[1,2]);assert_eq!(g.audio_hp_y,[3,4]);
        assert_eq!(g.audio_delay,[[5;3],[6;3]]);assert_eq!(g.audio_delay_pos,2);
        assert_eq!(g.read16(0x0400_0088),0x0200);
    }

    #[test]
    fn general_purpose_sio_has_pullups_and_si_falling_edge_irq() {
        let mut g=Gba::new();g.reset();
        g.write16(0x0400_0134,0x8100);
        assert_eq!(g.read16(0x0400_0134),0x810f,"all undriven link pins use their internal pull-ups");
        assert_eq!(g.data_read8(0x0400_0134),0x0f);
        assert_eq!(g.data_read8(0x0400_0135),0x81);
        assert_eq!(g.data_read32(0x0400_0134),0x0000_810f);
        g.write16(0x0400_0134,0x8110);
        assert_eq!(g.read16(0x0400_0134)&15,0x0e,"an SC output reads its low output latch while inputs remain high");
        g.write16(0x0400_0134,0x8144);
        assert_eq!(g.read16(0x0400_0202)&0x80,0);
        g.write16(0x0400_0134,0x8140);
        assert_ne!(g.read16(0x0400_0202)&0x80,0);
        g.write16(0x0400_0202,0x80);g.write16(0x0400_0134,0x8144);
        g.data_write8(0x0400_0134,0x40);
        assert_ne!(g.read16(0x0400_0202)&0x80,0,"a byte store observes the same SI falling edge");
    }

    #[test]
    fn soft_reset_initializes_entire_cpsr() {
        let mut g=Gba::new();
        g.cpsr=0xf000_00d3;g.write8(0x0300_7ffa,0);
        g.swi(0);
        assert_eq!(g.cpsr,0x1f);
        assert_eq!(g.r[15],0x0800_0000);
    }

    #[test]
    fn postflg_cannot_be_cleared_before_hardware_reset() {
        let mut g=Gba::new();
        g.write8(0x0400_0300,1);
        assert_eq!(g.read8(0x0400_0300),1);
        g.write8(0x0400_0300,0);
        assert_eq!(g.read8(0x0400_0300),1,"POSTFLG bit 0 is sticky once set");
        g.reset();
        assert_eq!(g.read8(0x0400_0300),0,"hardware reset clears POSTFLG for the bundled boot stub");
    }
}

static EMU: OnceLock<Mutex<Gba>> = OnceLock::new();
fn emu()->&'static Mutex<Gba>{EMU.get_or_init(||Mutex::new(Gba::new()))}

#[no_mangle] pub extern "C" fn emu_init()->i32{let _=emu();1}
#[no_mangle] pub extern "C" fn emu_rom_buffer()->*mut u8{emu().lock().unwrap().rom.as_mut_ptr()}
#[no_mangle] pub extern "C" fn emu_load_rom(len:i32)->i32{if len<0xc0||len as usize>ROM_CAP{return 0}let mut e=emu().lock().unwrap();e.rom_len=len as usize;let(flash_1m,save_kind,has_rtc,has_solar,has_tilt,has_gyro,has_rumble)={let data=&e.rom[..len as usize];let(flash_1m,save_kind)=Gba::detect_save(data);let(has_rtc,has_solar,has_tilt,has_gyro,has_rumble)=Gba::detect_peripherals(data);(flash_1m,save_kind,has_rtc,has_solar,has_tilt,has_gyro,has_rumble)};e.flash_1m=flash_1m;e.save_kind=save_kind;e.eeprom_bits=0;e.eeprom_busy=0;e.sram.fill(0xff);e.has_gpio=has_rtc||has_solar||has_gyro||has_rumble;e.has_rtc=has_rtc;e.has_solar=has_solar;e.has_tilt=has_tilt;e.has_gyro=has_gyro;e.has_rumble=has_rumble;e.rtc_control=0x40;e.rtc_regs=[0,1,1,0,0,0,0];e.rtc_set_cycle=e.cycles;e.rom[len as usize..].fill(0);e.reset();1}
#[no_mangle] pub extern "C" fn emu_reset()->i32{emu().lock().unwrap().reset();1}
#[no_mangle] pub extern "C" fn emu_set_keys(k:u32){let mut e=emu().lock().unwrap();e.keys=(k as u16)&0x3ff;let v=(!e.keys&0x3ff).to_le_bytes();e.io[0x130]=v[0];e.io[0x131]=v[1];e.update_key_irq()}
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
#[no_mangle] pub extern "C" fn emu_debug_dispcnt()->u64{let e=emu().lock().unwrap();((e.dispcnt_writes as u64)<<32)|e.last_dispcnt_pc as u64}
#[no_mangle] pub extern "C" fn emu_debug_timer(n:u32)->u64{let e=emu().lock().unwrap();let n=(n&3)as usize;(e.timer_overflows(n)<<32)|e.timer_seen[n]}
#[no_mangle] pub extern "C" fn emu_debug_dma_writes(n:u32)->u64{let e=emu().lock().unwrap();let n=(n&3)as usize;((e.dma_src_writes[n]as u64)<<32)|e.dma_src_pc[n]as u64}
#[no_mangle] pub extern "C" fn emu_debug_dma_cursor(n:u32)->u64{let e=emu().lock().unwrap();let n=(n&3)as usize;((e.dma_src_cur[n]as u64)<<32)|e.dma_dst_cur[n]as u64}
